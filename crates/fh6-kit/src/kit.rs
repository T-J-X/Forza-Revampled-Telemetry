//! [`Kit`]: the one object a host holds. It owns the fonts, images, meshes, tokens, palette, the
//! frame arena and the renderer.
use crate::cluster::{FontChoice, Layout, Setup};
use crate::images::{ImageError, Images};
use crate::math::Rect;
use crate::mesh::{MeshData, MeshId, Meshes};
use crate::paint::ImageId;
use crate::painter::Painter;
use crate::palette::Palette;
use crate::pool::Pool;
use crate::renderer::{FrameStats, GpuPassTime, Renderer};
use crate::scene::Scene;
use crate::text::{FontError, FontRole, Fonts};
use crate::tokens::Tokens;
use std::collections::HashSet;
use std::time::Duration;

/// Glyphs generated per frame at most when text uses characters not yet in the atlas.
const GLYPHS_PER_FRAME: usize = 16;

/// Frames from one making of room in a full glyph atlas to the next, at least. A frame that needs
/// more faces than one atlas holds then keeps the letters it has, instead of moving them on every
/// frame.
const ATLAS_REST: u32 = 30;

/// Errors creating the kit.
#[derive(Debug, thiserror::Error)]
pub enum KitError {
    /// The embedded font could not be loaded.
    #[error(transparent)]
    Font(#[from] FontError),
    /// An image failed to load.
    #[error(transparent)]
    Image(#[from] ImageError),
}

/// What a dash waits for before it can show: what was asked for while it was built
/// ([`Kit::awaiting`]) and in its rehearsals ([`Kit::rehearse`]) and is still on its way.
#[derive(Debug, Default)]
pub struct Awaited {
    pictures: Vec<ImageId>,
    /// The glyphs of a face, by its number.
    letters: HashSet<(u16, char)>,
    failed: bool,
}

impl Awaited {
    /// Whether nothing of it is on its way.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.pictures.is_empty() && self.letters.is_empty()
    }

    /// Whether the file of a picture could not be decoded. Build the dash again: this time
    /// [`Kit::load_image`] says so, and the dash draws what it draws without the picture.
    #[must_use]
    pub fn has_failed(&self) -> bool {
        self.failed
    }
}

/// The render kit.
#[derive(Debug)]
pub struct Kit {
    renderer: Renderer,
    fonts: Fonts,
    images: Images,
    tokens: Tokens,
    palette: Palette,
    scene: Scene,
    frame_scale: f32,
    /// Frames until a full glyph atlas may make room again: [`ATLAS_REST`] on the frame it does.
    atlas_rest: u32,
}

impl Kit {
    /// Creates the kit on an existing device (from `fh6-gpu` natively, or WebGPU in a browser).
    ///
    /// # Errors
    /// [`KitError::Font`] if the embedded fallback font fails to load.
    pub fn new(device: &wgpu::Device, queue: &wgpu::Queue, tokens: Tokens) -> Result<Self, KitError> {
        let fonts = Fonts::new()?;
        let images = Images::new(device, queue);
        let renderer = Renderer::new(device, queue, &images);
        let palette = Palette::family(&tokens, "modernDigital");
        Ok(Self {
            renderer,
            fonts,
            images,
            tokens,
            palette,
            scene: Scene::new(),
            frame_scale: 1.0,
            atlas_rest: 0,
        })
    }

    /// The tokens.
    #[must_use]
    pub fn tokens(&self) -> &Tokens {
        &self.tokens
    }

    /// Replaces the tokens (hot reload).
    pub fn set_tokens(&mut self, tokens: Tokens) {
        self.tokens = tokens;
    }

    /// The fonts.
    #[must_use]
    pub fn fonts(&self) -> &Fonts {
        &self.fonts
    }

    /// The fonts, for loading faces and assigning roles.
    pub fn fonts_mut(&mut self) -> &mut Fonts {
        &mut self.fonts
    }

    /// Binds the token font roles to loaded faces (call after loading `assets/fonts`).
    /// Returns how many roles found their family.
    pub fn bind_font_roles(&mut self) -> usize {
        self.fonts.bind_tokens(&self.tokens.fonts)
    }

    /// The font choice for a frame: the role faces, with `display_override` (a user font)
    /// replacing the display role when given.
    #[must_use]
    pub fn font_choice(&self, display_override: Option<crate::text::FontId>) -> FontChoice {
        FontChoice {
            display: display_override.unwrap_or_else(|| self.fonts.role(FontRole::Display)),
            text: self.fonts.role(FontRole::Text),
            wide: self.fonts.role(FontRole::Wide),
        }
    }

    /// The images.
    #[must_use]
    pub fn images(&self) -> &Images {
        &self.images
    }

    /// The images, for loading.
    pub fn images_mut(&mut self) -> &mut Images {
        &mut self.images
    }

    /// The mesh store.
    pub fn meshes_mut(&mut self) -> &mut Meshes {
        &mut self.renderer.meshes
    }

    /// Uploads a mesh.
    pub fn upload_mesh(&mut self, device: &wgpu::Device, queue: &wgpu::Queue, data: &MeshData) -> MeshId {
        self.renderer.meshes.upload(device, queue, data)
    }

    /// Loads an image file (`.png`, `.ktx2`, `.svg`).
    ///
    /// # Errors
    /// [`ImageError`] when it cannot be read or decoded.
    pub fn load_image(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        path: &std::path::Path,
    ) -> Result<ImageId, ImageError> {
        self.images.load_file(device, queue, path, None)
    }

    /// The palette used by the next frames.
    #[must_use]
    pub fn palette(&self) -> &Palette {
        &self.palette
    }

    /// Sets the palette.
    pub fn set_palette(&mut self, palette: Palette) {
        self.palette = palette;
    }

    /// Resources for creating clusters.
    pub fn setup<'a>(
        &'a mut self,
        device: &'a wgpu::Device,
        queue: &'a wgpu::Queue,
        assets: Option<&'a std::path::Path>,
    ) -> Setup<'a> {
        Setup {
            device,
            queue,
            images: &mut self.images,
            meshes: &mut self.renderer.meshes,
            fonts: &mut self.fonts,
            tokens: &self.tokens,
            assets,
        }
    }

    /// Starts a frame: clears the arena and returns a painter whose local space is `layout`.
    pub fn begin_frame(&mut self, layout: &Layout) -> Painter<'_> {
        self.fonts.next_frame();
        self.atlas_rest = self.atlas_rest.saturating_sub(1);
        self.record(layout)
    }

    /// An empty scene for a frame or a rehearsal, with room for its letters.
    fn record(&mut self, layout: &Layout) -> Painter<'_> {
        self.scene.clear();
        self.frame_scale = layout.scale;
        // Every dash and every step through the OSD's font list brings faces of up to 100 glyphs,
        // and the atlas holds about 25 whole faces. Once it is full, the next letters would be
        // missing for the rest of the session, so it makes room: here, where no recorded text
        // samples it.
        if self.atlas_rest == 0 && self.fonts.atlas_full() {
            self.fonts.make_room();
            self.atlas_rest = ATLAS_REST;
        }
        Painter::new(
            &mut self.scene,
            &self.fonts,
            &self.images,
            &self.palette,
            &self.tokens,
            layout.transform(),
        )
    }

    /// From now on no frame waits for what a dash needs for the first time: threads read and
    /// decode its pictures ([`Images::load_in_background`]) and rasterise its letters
    /// ([`Fonts::rasterise_in_background`]), and [`Kit::arrive`] brings them in. A host then shows a
    /// new dash once its pictures are in and a [`Kit::rehearse`] finds no letter missing.
    ///
    /// Without this call, and where no thread can start (`wasm32`), everything is there when the
    /// call that asks for it returns.
    ///
    /// Each thread runs `begin` first: a host lowers its priority there, because the game needs the
    /// processors more.
    pub fn load_in_background(&mut self, device: &wgpu::Device, queue: &wgpu::Queue, begin: fn()) {
        self.images.load_in_background(device, queue, begin);
        self.fonts.rasterise_in_background(begin);
    }

    /// One frame's share of what is on its way: the letters that are ready, and pictures until
    /// `budget_ms` has gone. Call it before [`Kit::begin_frame`], never between that and
    /// [`Kit::render`]. It never waits.
    ///
    /// Returns whether anything came in.
    pub fn arrive(&mut self, device: &wgpu::Device, queue: &wgpu::Queue, budget_ms: f64) -> bool {
        let letters = self.fonts.arrive();
        let pictures = self.images.arrive(device, queue, budget_ms);
        letters || pictures
    }

    /// Whether anything that was asked for is still on its way.
    #[must_use]
    pub fn is_loading(&self) -> bool {
        self.images.is_loading() || self.fonts.is_rasterising()
    }

    /// Records what `draw` draws in `layout`, shows none of it, and asks for the letters it lacks.
    /// Returns whether the next frame has them all, and those that come with them (a figure brings
    /// the other nine): until then a new dash would show gaps. Without a background they are made
    /// here, and it has. Like [`Kit::arrive`], for before [`Kit::begin_frame`].
    pub fn rehearse(&mut self, awaited: &mut Awaited, layout: &Layout, draw: impl FnOnce(&mut Painter<'_>)) -> bool {
        draw(&mut self.record(layout));
        let had_all = self.scene.missing_glyphs.is_empty() && !self.fonts.atlas_full();
        // What was asked for since is not its own.
        self.fonts.take_asked();
        self.fonts.generate_missing(&self.scene.missing_glyphs);
        self.scene.clear();
        awaited.letters.extend(self.fonts.take_asked());
        self.follow(awaited);
        awaited.is_empty() && (had_all || !self.fonts.has_background())
    }

    /// Looks what of `awaited` has come in since, and whether the file of a picture could not be
    /// decoded: for a host that waits for pictures without a dash to rehearse.
    pub fn follow(&self, awaited: &mut Awaited) {
        awaited.letters.retain(|&glyph| self.fonts.is_coming(glyph));
        awaited.failed |= awaited.pictures.iter().any(|&picture| self.images.has_failed(picture));
        awaited.pictures.retain(|&picture| !self.images.is_in(picture));
    }

    /// Runs `build`, which makes a dash, and returns it with what it waits for.
    pub fn awaiting<T>(&mut self, build: impl FnOnce(&mut Self) -> T) -> (T, Awaited) {
        // What was asked for before is not its own.
        self.images.take_awaited();
        self.fonts.take_asked();
        let dash = build(self);
        let awaited = Awaited {
            pictures: self.images.take_awaited(),
            letters: self.fonts.take_asked(),
            failed: false,
        };
        (dash, awaited)
    }

    /// The scene recorded since [`Kit::begin_frame`] (counts, bounds).
    #[must_use]
    pub fn scene(&self) -> &Scene {
        &self.scene
    }

    /// Renders the recorded frame into `output` (a `target_size` texture of `format`), at
    /// `opacity` (the visibility fade). Records into `encoder`; the caller submits it.
    #[allow(clippy::too_many_arguments)]
    pub fn render(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        encoder: &mut wgpu::CommandEncoder,
        output: &wgpu::TextureView,
        format: wgpu::TextureFormat,
        target_size: (u32, u32),
        opacity: f32,
    ) -> FrameStats {
        let margin = self.tokens.glow.max_bloom_radius * self.frame_scale;
        let stats = self.renderer.render(
            device,
            queue,
            encoder,
            &self.scene,
            &self.images,
            &mut self.fonts,
            output,
            format,
            target_size,
            opacity,
            margin,
        );
        // After the render, never before it: new glyphs can grow the atlas, and this frame's
        // glyph UVs are fractions of the height it was recorded at. The next frame uploads the
        // grown atlas and lays its text out on it.
        if !self.scene.missing_glyphs.is_empty() {
            let n = self.scene.missing_glyphs.len().min(GLYPHS_PER_FRAME);
            self.fonts.generate_missing(&self.scene.missing_glyphs[..n]);
        }
        stats
    }

    /// Call once every command buffer that carries a [`Kit::render`] since the previous call has
    /// been submitted (or dropped): the frame loop calls it right after its submit. Every staging
    /// slot written since then is mapped again, so a command buffer recorded before this call but
    /// submitted after it would fail its submit. The kit then reuses its upload staging buffers
    /// instead of letting
    /// `Queue::write_buffer` create one per frame; without the call it falls back to
    /// `write_buffer` after a few frames, which is correct but costs more CPU.
    pub fn frame_submitted(&mut self) {
        self.renderer.frame_submitted();
    }

    /// Allocates the work textures again, with `size` pixels. Otherwise they only ever grow, and
    /// their size takes part in the shaders' texture coordinates: after a larger drawing a few
    /// pixels come out one step lighter or darker. No eye sees that, but a test that compares bytes
    /// has to start every drawing from the same size.
    pub fn reset_work_size(&mut self, device: &wgpu::Device, size: (u32, u32)) {
        self.renderer.allocate_targets(device, size);
    }

    /// Attaches (or detaches) the refraction source: the captured game frame, as a texture
    /// view covering `rect` of the target in pixels. Glass with `Refraction::World` samples it.
    pub fn set_refraction_source(&mut self, source: Option<(wgpu::TextureView, Rect)>) {
        self.renderer.set_world(source);
    }

    /// True when a refraction source is attached.
    #[must_use]
    pub fn has_refraction_source(&self) -> bool {
        self.renderer.has_world()
    }

    /// Turns bloom on or off for every layer (quality setting; default on).
    pub fn set_bloom(&mut self, on: bool) {
        self.renderer.set_bloom(on);
    }

    /// Sets a premultiplied black underlay of `alpha` (0..1) under the whole target, applied in
    /// the clear and the resolve (so a full-screen dim, such as behind the OSD, costs no shape
    /// pass). It scales with the frame opacity. 0 (the default) turns it off.
    pub fn set_underlay(&mut self, alpha: f32) {
        self.renderer.set_underlay(alpha);
    }

    /// Sets the black the captured world (see [`Kit::set_refraction_source`]) is seen through,
    /// where it differs from the underlay: a caller that dims its own frame as well passes the
    /// undimmed alpha, so the world behind its glass is dimmed once. [`Kit::set_underlay`] resets
    /// it to the underlay, so call this after it.
    pub fn set_world_veil(&mut self, alpha: f32) {
        self.renderer.set_world_veil(alpha);
    }

    /// Sets the soft black pools under everything the next frames draw (see [`Pool`]): the same
    /// picture as painting them first, written in one pass that blends nothing. They stay set
    /// until the next call; an empty slice clears them. Pools that cannot show (no area, no
    /// alpha, a value that is not finite) are skipped, and only the first [`crate::MAX_POOLS`]
    /// of the rest are kept. Like everything drawn, they scale with the frame opacity.
    pub fn set_pools(&mut self, pools: &[Pool]) {
        self.renderer.set_pools(pools);
    }

    /// Enables GPU timestamp queries; false when the device lacks `TIMESTAMP_QUERY`.
    pub fn set_gpu_timing(&mut self, on: bool) -> bool {
        self.renderer.set_timing(on)
    }

    /// GPU time of the last submitted frame (blocks until it is available; for benches).
    #[must_use]
    pub fn gpu_time(&self, device: &wgpu::Device) -> Option<Duration> {
        self.renderer.read_gpu_time(device)
    }

    /// Times every pass of each frame, not only the whole frame (turns GPU timing on with it;
    /// turning the timeline off leaves frame timing as it is); false when the device lacks
    /// `TIMESTAMP_QUERY`. A diagnostic for benches: the extra timestamps cost a little GPU time.
    pub fn set_gpu_timeline(&mut self, on: bool) -> bool {
        self.renderer.set_timeline(on)
    }

    /// Every pass of the last frame, in order, when the pass timeline is on (blocks until it is
    /// available; for benches). Read it once after each `render` and its submit: the pass names
    /// belong to the last frame rendered.
    #[must_use]
    pub fn gpu_timeline(&self, device: &wgpu::Device) -> Option<Vec<GpuPassTime>> {
        self.renderer.read_gpu_timeline(device)
    }
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod tests {
    // `allow-unwrap-in-tests` covers the tests here, but not their helpers: it knows a test module
    // by a plain `cfg(test)`.
    #![allow(clippy::unwrap_used)]

    use super::*;
    use crate::color::Color;
    use crate::math::vec2;
    use crate::shape::Shape;
    use crate::testing::Offscreen;
    use crate::text::{FontId, TextStyle, ATLAS_MAX_HEIGHT};
    use std::future::Future;
    use std::path::Path;
    use std::pin::pin;
    use std::task::{Context, Poll, Waker};

    fn block_on<F: Future>(f: F) -> F::Output {
        let mut f = pin!(f);
        let mut cx = Context::from_waker(Waker::noop());
        loop {
            if let Poll::Ready(v) = f.as_mut().poll(&mut cx) {
                return v;
            }
            std::thread::yield_now();
        }
    }

    /// A kit on a device that draws nothing.
    fn kit_on_a_blank_device() -> (wgpu::Device, wgpu::Queue, Kit) {
        let mut desc = wgpu::InstanceDescriptor::new_without_display_handle();
        desc.backends = wgpu::Backends::NOOP;
        desc.backend_options.noop.enable = true;
        let instance = wgpu::Instance::new(desc);
        let adapter = block_on(instance.request_adapter(&wgpu::RequestAdapterOptions::default())).unwrap();
        let (device, queue) = block_on(adapter.request_device(&wgpu::DeviceDescriptor::default())).unwrap();
        let kit = Kit::new(&device, &queue, Tokens::default()).unwrap();
        (device, queue, kit)
    }

    /// [`kit_on_a_blank_device`] with the font pack loaded.
    fn kit_with_the_pack() -> (wgpu::Device, wgpu::Queue, Kit) {
        let (device, queue, mut kit) = kit_on_a_blank_device();
        // The pack's faces are deferred: the first text in one rasterises its whole preload set.
        kit.fonts_mut()
            .load_dir(&Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/fonts"))
            .unwrap();
        (device, queue, kit)
    }

    /// Renders the recorded frame into `target`, `size` pixels large, and submits it.
    fn submit(kit: &mut Kit, device: &wgpu::Device, queue: &wgpu::Queue, target: &Offscreen, size: (u32, u32)) {
        let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor::default());
        kit.render(
            device,
            queue,
            &mut encoder,
            target.view(),
            crate::testing::OFFSCREEN_FORMAT,
            size,
            1.0,
        );
        queue.submit([encoder.finish()]);
        kit.frame_submitted();
    }

    /// The work textures only ever grow. After a reset a larger drawing before it must not show any
    /// more, or a picture test depends on the order it runs in.
    #[test]
    fn a_reset_forgets_the_size_of_earlier_drawings() {
        const SCREEN: (u32, u32) = (1920, 1080);
        const WORK: (u32, u32) = (1024, 512);
        let (device, queue, mut kit) = kit_on_a_blank_device();
        let target = Offscreen::new(&device, SCREEN.0, SCREEN.1);
        let layout = Layout::centered(vec2(960.0, 540.0), 1.0, SCREEN);
        // Draws a rectangle of this size and returns the size of the work textures after it.
        let work_after = |kit: &mut Kit, w: f32, h: f32| {
            let rect = Rect::from_xywh(-0.5 * w, -0.5 * h, w, h);
            kit.begin_frame(&layout).fill(&Shape::rect(rect), Color::WHITE);
            submit(kit, &device, &queue, &target, SCREEN);
            kit.renderer.targets_size()
        };
        assert_eq!(work_after(&mut kit, 1920.0, 1080.0), Some(SCREEN));
        assert_eq!(work_after(&mut kit, 700.0, 280.0), Some(SCREEN), "they only grow");
        kit.reset_work_size(&device, WORK);
        assert_eq!(work_after(&mut kit, 700.0, 280.0), Some(WORK));
    }

    /// Glyph UVs are fractions of the atlas height at recording. A frame whose new glyphs grow
    /// the atlas must still sample the atlas it was recorded with, or every letter in it shows a
    /// slice of another one.
    #[test]
    fn a_frame_samples_the_atlas_it_was_recorded_with() {
        const SIZE: (u32, u32) = (64, 64);
        let (device, queue, mut kit) = kit_with_the_pack();
        let target = Offscreen::new(&device, SIZE.0, SIZE.1);
        let layout = Layout::centered(vec2(32.0, 32.0), 1.0, SIZE);
        let mut grew = 0;
        for face in 0..kit.fonts().len() {
            let recorded = kit.fonts.atlas.height;
            if recorded >= ATLAS_MAX_HEIGHT {
                break;
            }
            let style = TextStyle::new(FontId(u16::try_from(face).unwrap()), 20.0);
            kit.begin_frame(&layout).text(vec2(0.0, 0.0), "Ag", &style);
            submit(&mut kit, &device, &queue, &target, SIZE);
            assert_eq!(
                kit.renderer.atlas_texture_height(),
                recorded,
                "face {face}: recorded on one atlas height, drawn from another"
            );
            grew += u32::from(kit.fonts.atlas.height > recorded);
        }
        assert!(grew > 0, "the atlas never grew, so the test proved nothing");
    }

    /// Stepping through the dashes or the font list fills the atlas. What is drawn then must have
    /// its letters all the same: a gear digit that found no room was gone for the whole session.
    /// And what was on the screen before keeps its own, without a gap of one frame.
    #[test]
    fn a_full_atlas_makes_room_and_no_letter_is_lost() {
        const SIZE: (u32, u32) = (64, 64);
        let (device, queue, mut kit) = kit_with_the_pack();
        let target = Offscreen::new(&device, SIZE.0, SIZE.1);
        let layout = Layout::centered(vec2(32.0, 32.0), 1.0, SIZE);
        // One frame with two digits in `face`: how many of them were drawn.
        let draw = |kit: &mut Kit, face: usize| {
            let style = TextStyle::new(FontId(u16::try_from(face).unwrap()), 10.0);
            kit.begin_frame(&layout).text(vec2(0.0, 0.0), "08", &style);
            let drawn = kit.scene().instance_count();
            submit(kit, &device, &queue, &target, SIZE);
            drawn
        };

        // Kept from starting again, the atlas fills up, and a face that finds no room never gets
        // its digits.
        kit.atlas_rest = u32::MAX;
        let faces = kit.fonts().len();
        let lost = (0..faces)
            .find(|&face| (0..8).all(|_| draw(&mut kit, face) < 2))
            .expect("the pack fills the atlas");
        assert!(
            kit.fonts.atlas_full(),
            "face {lost} lost its digits while there was room"
        );

        // Free to make room, it takes none from the face drawn before.
        kit.atlas_rest = 0;
        assert_eq!(draw(&mut kit, lost - 1), 2, "face {} lost its digits", lost - 1);
        // The other one has its digits one frame later, and so has every face after it.
        for face in lost..faces.min(lost + 5) {
            let late = (0..8).take_while(|_| draw(&mut kit, face) < 2).count();
            assert!(late <= 1, "face {face}: {late} frames without its digits");
        }
        assert!(!kit.fonts.atlas_full());
    }

    /// With the dashes of the menu there are up to four rehearsals a frame, and the atlas would move
    /// its letters every sixth frame instead of every thirtieth.
    #[test]
    fn a_rehearsal_is_no_frame() {
        let (_, _, mut kit) = kit_with_the_pack();
        let layout = Layout::centered(vec2(32.0, 32.0), 1.0, (64, 64));
        kit.atlas_rest = 9;
        for _ in 0..4 {
            kit.rehearse(&mut Awaited::default(), &layout, |_| {});
        }
        assert_eq!(kit.atlas_rest, 9);
        kit.begin_frame(&layout);
        assert_eq!(kit.atlas_rest, 8);
    }

    /// Frames until `draw` has all it waits for.
    fn rehearse_until_ready(
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        kit: &mut Kit,
        awaited: &mut Awaited,
        draw: impl Fn(&mut Painter<'_>),
    ) {
        let layout = Layout::centered(vec2(32.0, 32.0), 1.0, (64, 64));
        let started = std::time::Instant::now();
        while !kit.rehearse(awaited, &layout, &draw) {
            assert!(started.elapsed().as_secs() < 60, "something never came in");
            std::thread::sleep(std::time::Duration::from_millis(1));
            kit.arrive(device, queue, 1.0);
        }
        assert!(awaited.is_empty());
    }

    /// A PNG of `size` x `size` in the temporary folder.
    fn png_file(name: &str, size: u32) -> std::path::PathBuf {
        let path = std::env::temp_dir().join(format!("fh6-kit-{}-{name}.png", std::process::id()));
        let mut encoder = png::Encoder::new(std::fs::File::create(&path).unwrap(), size, size);
        encoder.set_color(png::ColorType::Grayscale);
        let mut writer = encoder.write_header().unwrap();
        writer.write_image_data(&vec![90; (size * size) as usize]).unwrap();
        path
    }

    /// A host gives up on a dash when nothing comes in any more, so it has to know.
    #[test]
    fn a_frames_share_says_whether_anything_came_in() {
        let (device, queue, mut kit) = kit_with_the_pack();
        kit.load_in_background(&device, &queue, || {});
        assert!(!kit.arrive(&device, &queue, f64::MAX), "nothing was asked for");
        let shares = |kit: &mut Kit| {
            let started = std::time::Instant::now();
            let mut shares = 0;
            while kit.is_loading() {
                shares += u32::from(kit.arrive(&device, &queue, 0.0));
                assert!(started.elapsed().as_secs() < 60, "something never came in");
            }
            assert!(!kit.arrive(&device, &queue, f64::MAX), "all of it was in");
            shares
        };
        let path = png_file("share", 2048);
        kit.load_image(&device, &queue, &path).unwrap();
        // It is decoded, then its 16 MiB are copied a step at a time.
        assert!(shares(&mut kit) > 16);
        std::fs::remove_file(&path).unwrap();
        let face = kit.fonts().find("Michroma", 400, false).unwrap();
        kit.fonts_mut().preload_text(face, "4");
        assert!(shares(&mut kit) > 0, "letters count as well");
    }

    #[test]
    fn every_thread_begins_with_what_the_host_wants() {
        static BEGUN: std::sync::Mutex<Vec<String>> = std::sync::Mutex::new(Vec::new());
        fn begin() {
            let name = std::thread::current().name().unwrap_or_default().to_owned();
            BEGUN.lock().unwrap().push(name);
        }
        let (device, queue, mut kit) = kit_with_the_pack();
        kit.load_in_background(&device, &queue, begin);
        let face = kit.fonts().find("Michroma", 400, false).unwrap();
        kit.fonts_mut().ensure_preloaded(face);
        let path = png_file("begin", 64);
        kit.load_image(&device, &queue, &path).unwrap();
        while kit.is_loading() {
            kit.arrive(&device, &queue, f64::MAX);
            std::thread::sleep(std::time::Duration::from_millis(1));
        }
        std::fs::remove_file(&path).unwrap();
        let begun = BEGUN.lock().unwrap();
        for name in ["fh6-pictures", "fh6-glyphs"] {
            assert!(begun.iter().any(|thread| thread == name), "{name}: {begun:?}");
        }
    }

    /// The driver has stepped past other dashes: theirs are hundreds of letters.
    #[test]
    fn a_dash_does_not_wait_for_the_letters_of_others() {
        let (device, queue, mut kit) = kit_with_the_pack();
        kit.load_in_background(&device, &queue, || {});
        let face = kit.fonts().find("Michroma", 400, false).unwrap();
        for other in (1..10).map(FontId).filter(|&other| other != face) {
            kit.fonts_mut().ensure_preloaded(other);
        }
        let mut awaited = Awaited::default();
        rehearse_until_ready(&device, &queue, &mut kit, &mut awaited, |p| {
            p.text(vec2(0.0, 0.0), "8 N", &TextStyle::new(face, 10.0));
        });
        assert!(kit.is_loading(), "it waited for every letter there is");
    }

    #[test]
    fn a_dash_waits_for_the_text_it_named_when_it_was_built() {
        let (device, queue, mut kit) = kit_with_the_pack();
        kit.load_in_background(&device, &queue, || {});
        let (style, mut awaited) = kit.awaiting(|kit| {
            let face = kit.fonts().find("Michroma", 400, false).unwrap();
            kit.fonts_mut().preload_text(face, "\u{e9}");
            TextStyle::new(face, 10.0)
        });
        // It does not show it yet.
        rehearse_until_ready(&device, &queue, &mut kit, &mut awaited, |_| {});
        let layout = Layout::centered(vec2(32.0, 32.0), 1.0, (64, 64));
        kit.begin_frame(&layout).text(vec2(0.0, 0.0), "\u{e9}", &style);
        assert_eq!(kit.scene().instance_count(), 1);
    }

    /// A file that was copied by half has a header, so the dash is built with a picture that never
    /// comes. Without a background it is told so, and draws its own stand-in.
    #[test]
    fn a_dash_learns_that_a_picture_could_not_be_read() {
        let (device, queue, mut kit) = kit_with_the_pack();
        kit.load_in_background(&device, &queue, || {});
        let path = png_file("half", 300);
        let whole = std::fs::read(&path).unwrap();
        std::fs::write(&path, &whole[..whole.len() * 2 / 3]).unwrap();
        let (picture, mut awaited) = kit.awaiting(|kit| kit.load_image(&device, &queue, &path));
        assert!(picture.is_ok() && !awaited.is_empty());
        rehearse_until_ready(&device, &queue, &mut kit, &mut awaited, |_| {});
        let failed = awaited.has_failed();
        let (again, awaited) = kit.awaiting(|kit| kit.load_image(&device, &queue, &path));
        std::fs::remove_file(&path).unwrap();
        assert!(failed);
        assert!(again.is_err() && awaited.is_empty() && !awaited.has_failed());
    }

    /// With the background on, no frame waits for a new dash's letters: a rehearsal asks for them
    /// and says when they are all there.
    #[test]
    fn a_dash_is_rehearsed_until_no_letter_is_missing() {
        let (device, queue, mut kit) = kit_with_the_pack();
        kit.load_in_background(&device, &queue, || {});
        let face = kit.fonts().find("Michroma", 400, false).unwrap();
        let layout = Layout::centered(vec2(32.0, 32.0), 1.0, (64, 64));
        let dash = |p: &mut Painter<'_>| {
            p.text(vec2(0.0, 0.0), "8 N", &TextStyle::new(face, 10.0));
        };
        let mut awaited = Awaited::default();
        assert!(
            !kit.rehearse(&mut awaited, &layout, dash),
            "its letters cannot be there yet"
        );
        assert!(kit.is_loading(), "they were made while the frame waited");
        rehearse_until_ready(&device, &queue, &mut kit, &mut awaited, dash);
        assert_eq!(kit.scene().instance_count(), 0, "a rehearsal is not shown");
        dash(&mut kit.begin_frame(&layout));
        assert_eq!(kit.scene().instance_count(), 2, "its first frame has every letter");
        kit.begin_frame(&layout)
            .text(vec2(0.0, 0.0), "4 7", &TextStyle::new(face, 10.0));
        assert_eq!(kit.scene().instance_count(), 2, "and the figures that come next");
    }
}
