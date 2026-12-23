//! The image store: PNG, KTX2 and SVG (through resvg) textures, plus GPU views registered by
//! other passes (the fluid dye, the refraction capture). Images load once; every texture has a
//! mip chain so logos stay clean when drawn small. A host with frames to keep has its pictures read
//! and decoded beside them ([`Images::load_in_background`]).
use crate::arrivals::Workers;
use crate::clock::Stamp;
use crate::color::{linear_to_srgb, srgb_to_linear, Color};
use crate::paint::ImageId;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

/// Errors loading images.
#[derive(Debug, thiserror::Error)]
pub enum ImageError {
    /// Reading the file failed.
    #[error("reading {path}: {source}")]
    Io {
        /// The file.
        path: String,
        /// The cause.
        source: std::io::Error,
    },
    /// The PNG could not be decoded.
    #[error("decoding PNG: {0}")]
    Png(String),
    /// The KTX2 container could not be read or uses an unsupported format.
    #[error("KTX2: {0}")]
    Ktx2(String),
    /// The SVG could not be parsed or rendered.
    #[error("SVG: {0}")]
    Svg(String),
    /// The file extension is not png, ktx2 or svg.
    #[error("unsupported image type {0:?}")]
    Unsupported(String),
    /// The image is empty or larger than the device allows.
    #[error("image size {width}x{height} is not supported (max {max})")]
    Size {
        /// Width.
        width: u32,
        /// Height.
        height: u32,
        /// Device limit.
        max: u32,
    },
}

#[derive(Debug)]
struct Entry {
    _texture: Option<wgpu::Texture>,
    bind_group: wgpu::BindGroup,
    size: (u32, u32),
    /// The size of the picture the texture was made from (see [`Images::source_size`]).
    source: (u32, u32),
    mips: u32,
    /// Texels are straight alpha (premultiply in the shader).
    straight: bool,
    /// Drawn in its own colour ([`Images::keeps_colour`]).
    own_colour: bool,
}

/// A file that [`Images::load_file`] uploaded: its path, the SVG size it was rasterised at, and
/// its length and modification time, so a changed file is loaded again.
#[derive(Debug, Clone, PartialEq, Eq)]
struct FileKey {
    path: PathBuf,
    svg_size: Option<(u32, u32)>,
    len: u64,
    modified: Option<SystemTime>,
}

/// One plate's fasteners and what they were found for (see [`Images::scrim_fasteners`]).
#[derive(Debug, Clone, Copy)]
struct ScrimFasteners {
    plate: crate::scrim::FastenerPlate,
    places: crate::scrim::Fasteners,
}

/// What a thread does for a picture.
#[derive(Debug)]
enum PictureJob {
    /// Reads and decodes the PNG file of `image`, whose texels take `bytes`.
    Read {
        image: ImageId,
        path: PathBuf,
        bytes: usize,
    },
    /// Frees the texels of a picture that is on the card: up to 85 MiB, which takes a while too.
    Free(MipChain),
}

impl PictureJob {
    /// The memory its result takes until it is on the card.
    fn weight(&self) -> usize {
        match self {
            Self::Read { bytes, .. } => *bytes,
            Self::Free(_) => 0,
        }
    }
}

/// A picture as it comes back.
#[derive(Debug)]
struct Decoded {
    image: ImageId,
    result: Result<MipChain, ImageError>,
}

fn do_picture_job(job: PictureJob) -> Option<Decoded> {
    let (image, path) = match job {
        PictureJob::Read { image, path, .. } => (image, path),
        PictureJob::Free(chain) => {
            drop(chain);
            return None;
        }
    };
    // Whoever asked is waiting for an answer: a decoder that gives up in a panic is one too.
    let result = std::panic::catch_unwind(|| decode_file(&path))
        .unwrap_or_else(|_| Err(ImageError::Png(format!("the decoder failed on {}", path.display()))));
    Some(Decoded { image, result })
}

fn decode_file(path: &Path) -> Result<MipChain, ImageError> {
    let bytes = std::fs::read(path).map_err(|source| ImageError::Io {
        path: path.display().to_string(),
        source,
    })?;
    decode_png_mips(&bytes, u32::MAX)
}

/// A picture that has been handed out and has no texels yet.
#[derive(Debug)]
struct Coming {
    image: ImageId,
    label: String,
    asked: Stamp,
    /// Of its texels ([`PictureJob::weight`]).
    bytes: usize,
    /// The texels, once a thread has decoded them.
    chain: Option<MipChain>,
    /// The texture they are being copied into.
    upload: Option<MipUpload>,
}

/// The pictures that are read and decoded beside the frames ([`Images::load_in_background`]).
#[derive(Debug)]
struct Background {
    workers: Workers<PictureJob, Option<Decoded>>,
    /// In the order they were asked for last.
    coming: Vec<Coming>,
    /// See [`Images::take_awaited`].
    awaited: Vec<ImageId>,
    /// One clear texel: what a picture draws until it is in.
    clear: wgpu::BindGroup,
}

impl Background {
    /// Notes that `image` was handed out, if it is still on its way: then it comes before
    /// everything that was asked for since.
    fn hand_out(&mut self, image: ImageId) {
        let Some(i) = self.coming.iter().position(|c| c.image == image) else {
            return;
        };
        self.coming[i..].rotate_left(1);
        self.workers
            .raise(|job| matches!(job, PictureJob::Read { image: of, .. } if *of == image));
        if !self.awaited.contains(&image) {
            self.awaited.push(image);
        }
    }
}

/// Every image the kit can draw. Slot 0 is a 1x1 white texel used by draws without an image.
#[derive(Debug)]
pub struct Images {
    entries: Vec<Entry>,
    /// The files already uploaded. The app builds a cluster again whenever the view or theme
    /// changes, and the cluster loads its files in `new()`: this hands it the textures it already
    /// has instead of decoding and uploading them again (and keeping both copies).
    files: Vec<(FileKey, ImageId)>,
    /// The files that turned out to be damaged after their image was handed out: whoever asks for
    /// one again is told so at once.
    failed: Vec<(FileKey, ImageId)>,
    background: Option<Background>,
    layout: wgpu::BindGroupLayout,
    max_dim: u32,
    bc: bool,
    /// The dash blocker's carbon plate pieces (`scrim::load_plates`), none until loaded.
    scrim: crate::scrim::ScrimPlates,
    /// The plate's fasteners with the plate and dash they were found for: finding them walks the
    /// distance fields of both, so it runs when one changes, not every frame.
    scrim_fasteners: std::cell::Cell<Option<ScrimFasteners>>,
}

/// Most images that can be loaded.
pub const MAX_IMAGES: usize = 4096;

/// Most threads that decode pictures ([`Images::load_in_background`]). A 4096 px picture takes up
/// to 250 MiB while it is decoded, and the game needs the memory more.
const PICTURE_THREADS: usize = 3;
/// The most texels, in bytes, that are being decoded or wait for the card: two of the largest
/// pictures there are. A driver who holds the button asks for one dash after the other, 0.6 GiB
/// for them all.
const PICTURES_HELD: usize = 172 << 20;

impl Images {
    pub(crate) fn new(device: &wgpu::Device, queue: &wgpu::Queue) -> Self {
        let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("fh6-kit image layout"),
            entries: &[wgpu::BindGroupLayoutEntry {
                binding: 0,
                visibility: wgpu::ShaderStages::FRAGMENT,
                ty: wgpu::BindingType::Texture {
                    sample_type: wgpu::TextureSampleType::Float { filterable: true },
                    view_dimension: wgpu::TextureViewDimension::D2,
                    multisampled: false,
                },
                count: None,
            }],
        });
        let mut images = Self {
            entries: Vec::with_capacity(64),
            files: Vec::new(),
            failed: Vec::new(),
            background: None,
            layout,
            max_dim: device.limits().max_texture_dimension_2d,
            bc: device.features().contains(wgpu::Features::TEXTURE_COMPRESSION_BC),
            scrim: crate::scrim::ScrimPlates::default(),
            scrim_fasteners: std::cell::Cell::new(None),
        };
        images.upload_rgba8(device, queue, 1, 1, &[255, 255, 255, 255], "white");
        images
    }

    pub(crate) fn layout(&self) -> &wgpu::BindGroupLayout {
        &self.layout
    }

    /// The bind group of `id`, falling back to the white texel for unknown ids.
    pub(crate) fn bind_group(&self, id: Option<ImageId>) -> Option<&wgpu::BindGroup> {
        let i = id.map_or(0, |i| i.0 as usize);
        self.entries
            .get(i)
            .or_else(|| self.entries.first())
            .map(|e| &e.bind_group)
    }

    /// The dash blocker's carbon plate pieces, as [`crate::scrim::load_plates`] left them.
    #[must_use]
    pub fn scrim_plates(&self) -> &crate::scrim::ScrimPlates {
        &self.scrim
    }

    /// Keeps the dash blocker's carbon plate pieces for [`crate::scrim::draw_scrim`].
    pub fn set_scrim_plates(&mut self, plates: crate::scrim::ScrimPlates) {
        self.scrim = plates;
    }

    /// The fasteners of `plate`, found with `find` only when it changed since the last call.
    pub(crate) fn scrim_fasteners(
        &self,
        plate: crate::scrim::FastenerPlate,
        find: impl FnOnce() -> crate::scrim::Fasteners,
    ) -> crate::scrim::Fasteners {
        if let Some(c) = self.scrim_fasteners.get() {
            if c.plate == plate {
                return c.places;
            }
        }
        let places = find();
        self.scrim_fasteners.set(Some(ScrimFasteners { plate, places }));
        places
    }

    /// Size in texels.
    #[must_use]
    pub fn size(&self, id: ImageId) -> Option<(u32, u32)> {
        self.entries.get(id.0 as usize).map(|e| e.size)
    }

    /// The size of the picture the image was made from: what to lay it out by. It is the
    /// texture's size ([`Images::size`]) unless the upload left out the largest levels
    /// ([`decode_png_mips`]). A 1024 x 95 picture kept from 512 px down is a 512 x 47 texture,
    /// whose own aspect is 1% off the picture's.
    #[must_use]
    pub fn source_size(&self, id: ImageId) -> Option<(u32, u32)> {
        self.entries.get(id.0 as usize).map(|e| e.source)
    }

    /// Number of mip levels.
    #[must_use]
    pub fn mip_count(&self, id: ImageId) -> u32 {
        self.entries.get(id.0 as usize).map_or(1, |e| e.mips)
    }

    pub(crate) fn is_straight(&self, id: ImageId) -> bool {
        self.entries.get(id.0 as usize).is_some_and(|e| e.straight)
    }

    /// Whether the picture is drawn in its own colour ([`MipChain::in_own_colour`]): a paint's
    /// tint then only says how light it is, and how opaque.
    #[must_use]
    pub fn keeps_colour(&self, id: ImageId) -> bool {
        self.entries.get(id.0 as usize).is_some_and(|e| e.own_colour)
    }

    /// Number of images (including the white texel).
    #[must_use]
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    /// Never true (the white texel is always present).
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    /// Loads a `.png`, `.ktx2` or `.svg` file. SVGs are rasterised at `svg_size` (or their own
    /// size when `None`). A file loaded before, unchanged (same length and modification time)
    /// and at the same SVG size, returns the same image without reading it again.
    ///
    /// After [`Images::load_in_background`] a new `.png` is only looked at here, for its size: its
    /// texels come in later.
    ///
    /// # Errors
    /// [`ImageError`] when the file cannot be read or decoded.
    pub fn load_file(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        path: &Path,
        svg_size: Option<(u32, u32)>,
    ) -> Result<ImageId, ImageError> {
        let meta = std::fs::metadata(path).ok();
        let key = FileKey {
            path: path.to_path_buf(),
            svg_size,
            len: meta.as_ref().map_or(0, std::fs::Metadata::len),
            modified: meta.and_then(|m| m.modified().ok()),
        };
        if let Some(&(_, id)) = self.files.iter().find(|(k, _)| *k == key) {
            if let Some(background) = self.background.as_mut() {
                background.hand_out(id);
            }
            return Ok(id);
        }
        if self.failed.iter().any(|(k, _)| *k == key) {
            return Err(ImageError::Png(format!("{} is damaged", path.display())));
        }
        let ext = path
            .extension()
            .and_then(|e| e.to_str())
            .map(str::to_ascii_lowercase)
            .unwrap_or_default();
        let label = path.file_name().and_then(|n| n.to_str()).unwrap_or("image");
        if ext == "png" && self.background.is_some() {
            let size = png_file_size(path)?;
            self.check_size(size.0, size.1)?;
            if let Some(id) = self.load_later(path, size, label) {
                self.files.push((key, id));
                return Ok(id);
            }
        }
        let bytes = std::fs::read(path).map_err(|source| ImageError::Io {
            path: path.display().to_string(),
            source,
        })?;
        let id = match ext.as_str() {
            "png" => self.load_png(device, queue, &bytes, label),
            "ktx2" => self.load_ktx2(device, queue, &bytes, label),
            "svg" => self.load_svg(device, queue, &bytes, svg_size, label),
            other => Err(ImageError::Unsupported(other.to_string())),
        }?;
        self.files.push((key, id));
        Ok(id)
    }

    /// From now on a frame never waits for a PNG file: [`Images::load_file`] hands out its id at
    /// once, with its size, and threads read and decode it. It draws nothing until it is in. The
    /// host gives [`Images::arrive`] a share of every frame, and shows a dash once everything it
    /// was built with is in ([`crate::Kit::awaiting`]).
    ///
    /// Where no thread can start (`wasm32`), files load as before.
    pub fn load_in_background(&mut self, device: &wgpu::Device, queue: &wgpu::Queue) {
        if self.background.is_some() {
            return;
        }
        let threads = std::thread::available_parallelism().map_or(1, |n| n.get() / 4);
        let limit: (usize, fn(&PictureJob) -> usize) = (PICTURES_HELD, PictureJob::weight);
        let threads = threads.clamp(1, PICTURE_THREADS);
        let Some(workers) = Workers::start_limited("fh6-pictures", threads, limit, do_picture_job) else {
            tracing::warn!("no picture thread started: a dash holds the frame while its files load");
            return;
        };
        let clear = MipChain::from_premultiplied(1, 1, vec![0; 4], u32::MAX);
        let texture = whole_texture(device, queue, &clear, "clear");
        let view = texture.create_view(&wgpu::TextureViewDescriptor::default());
        self.background = Some(Background {
            workers,
            coming: Vec::new(),
            awaited: Vec::new(),
            clear: self.make_bind_group(device, &view),
        });
    }

    /// The pictures handed out since the last call that are not in yet: what the dash built in
    /// between has to wait for.
    pub(crate) fn take_awaited(&mut self) -> Vec<ImageId> {
        self.background
            .as_mut()
            .map_or_else(Vec::new, |background| std::mem::take(&mut background.awaited))
    }

    /// Whether nothing more will come of `id`: its texels are in, or its file could not be decoded.
    pub(crate) fn is_in(&self, id: ImageId) -> bool {
        !self
            .background
            .as_ref()
            .is_some_and(|background| background.coming.iter().any(|c| c.image == id))
    }

    /// Whether the file of `id` could not be decoded: it draws nothing, now and later.
    pub(crate) fn has_failed(&self, id: ImageId) -> bool {
        self.failed.iter().any(|&(_, failed)| failed == id)
    }

    /// One frame's share of the pictures on their way: copies what is decoded to the card, a step
    /// at a time until `budget_ms` has gone, the picture asked for last first. Never waits.
    ///
    /// Returns whether anything of them came in.
    pub fn arrive(&mut self, device: &wgpu::Device, queue: &wgpu::Queue, budget_ms: f64) -> bool {
        let started = Stamp::now();
        let Some(mut background) = self.background.take() else {
            return false;
        };
        let mut any = false;
        while let Some(done) = background.workers.try_next() {
            let Some(Decoded { image, result }) = done else {
                continue;
            };
            let Some(i) = background.coming.iter().position(|c| c.image == image) else {
                continue;
            };
            any = true;
            let result = result.and_then(|chain| match self.size(image) {
                Some(size) if size == chain.size() => Ok(chain),
                _ => Err(ImageError::Png("the file changed while it was read".into())),
            });
            match result {
                Ok(chain) => background.coming[i].chain = Some(chain),
                Err(error) => {
                    let coming = background.coming.remove(i);
                    background.workers.release(coming.bytes);
                    tracing::warn!(%error, picture = coming.label, "a picture did not load; its place stays empty");
                    if let Some(i) = self.files.iter().position(|&(_, id)| id == image) {
                        self.failed.push(self.files.swap_remove(i));
                    }
                }
            }
        }
        while let Some(i) = background.coming.iter().rposition(|c| c.chain.is_some()) {
            any = true;
            let coming = &mut background.coming[i];
            let copied = coming.chain.as_ref().and_then(|chain| {
                copy_step(
                    device,
                    queue,
                    &mut coming.upload,
                    chain,
                    &coming.label,
                    PICTURE_STEP_BYTES,
                )
            });
            if let Some(texture) = copied {
                let coming = background.coming.remove(i);
                self.fill(device, coming.image, texture);
                // Before the next picture may take their place in memory.
                if let Some(chain) = coming.chain {
                    background.workers.ask(PictureJob::Free(chain));
                }
                background.workers.release(coming.bytes);
                let ms = coming.asked.elapsed().as_secs_f64() * 1000.0;
                tracing::debug!(picture = coming.label, ms, "picture in");
            }
            if started.elapsed().as_secs_f64() * 1000.0 >= budget_ms {
                break;
            }
        }
        self.background = Some(background);
        any
    }

    /// Whether a picture that was handed out is still on its way.
    #[must_use]
    pub fn is_loading(&self) -> bool {
        self.background.as_ref().is_some_and(|b| !b.coming.is_empty())
    }

    /// Hands out an image of `size` for the PNG at `path`, which draws nothing until
    /// [`Images::arrive`] has it. `None` without a background.
    fn load_later(&mut self, path: &Path, size: (u32, u32), label: &str) -> Option<ImageId> {
        let background = self.background.as_mut()?;
        let image = ImageId(self.entries.len() as u32);
        self.entries.push(Entry {
            _texture: None,
            bind_group: background.clear.clone(),
            size,
            source: size,
            mips: mip_count(size.0, size.1),
            straight: false,
            own_colour: false,
        });
        let bytes = chain_bytes(size.0, size.1);
        background.coming.push(Coming {
            image,
            label: label.to_owned(),
            asked: Stamp::now(),
            bytes,
            chain: None,
            upload: None,
        });
        background.workers.ask(PictureJob::Read {
            image,
            path: path.to_path_buf(),
            bytes,
        });
        background.hand_out(image);
        Some(image)
    }

    /// Gives an image that was handed out before its texels its texture.
    fn fill(&mut self, device: &wgpu::Device, id: ImageId, texture: wgpu::Texture) {
        let view = texture.create_view(&wgpu::TextureViewDescriptor::default());
        let bind_group = self.make_bind_group(device, &view);
        if let Some(e) = self.entries.get_mut(id.0 as usize) {
            e.bind_group = bind_group;
            e._texture = Some(texture);
        }
    }

    /// Decodes a PNG (any colour type) and uploads it premultiplied with mips.
    ///
    /// # Errors
    /// [`ImageError::Png`] when decoding fails.
    pub fn load_png(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        bytes: &[u8],
        label: &str,
    ) -> Result<ImageId, ImageError> {
        let (w, h, rgba) = decode_png(bytes)?;
        self.check_size(w, h)?;
        Ok(self.upload_rgba8(device, queue, w, h, &rgba, label))
    }

    /// Rasterises an SVG with resvg at `size` (its own size when `None`), fitted with its
    /// aspect ratio kept, and uploads it.
    ///
    /// # Errors
    /// [`ImageError::Svg`] when the SVG cannot be parsed.
    pub fn load_svg(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        bytes: &[u8],
        size: Option<(u32, u32)>,
        label: &str,
    ) -> Result<ImageId, ImageError> {
        let (w, h, rgba) = rasterize_svg(bytes, size)?;
        self.check_size(w, h)?;
        Ok(self.upload_premultiplied_srgb8(device, queue, w, h, &rgba, label))
    }

    /// Loads a KTX2 texture: `R8G8B8A8_SRGB` / `_UNORM`, the HDR formats `R16G16B16A16_SFLOAT`
    /// and `E5B9G9R9_UFLOAT_PACK32` (environment maps), or BC7 when the device supports BC
    /// compression; each optionally zstd-supercompressed. Stored mips are used as-is.
    ///
    /// # Errors
    /// [`ImageError::Ktx2`] for malformed files and unsupported formats.
    pub fn load_ktx2(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        bytes: &[u8],
        label: &str,
    ) -> Result<ImageId, ImageError> {
        let reader = ktx2::Reader::new(bytes).map_err(|e| ImageError::Ktx2(e.to_string()))?;
        let header = reader.header();
        let (w, h) = (header.pixel_width, header.pixel_height.max(1));
        self.check_size(w, h)?;
        if header.layer_count > 1 || header.face_count != 1 || header.pixel_depth > 1 {
            return Err(ImageError::Ktx2("only single 2D images are supported".into()));
        }
        let fmt = header
            .format
            .ok_or_else(|| ImageError::Ktx2("Basis Universal is not supported".into()))?;
        let premultiplied = reader.is_alpha_premultiplied().unwrap_or(false);
        let (format, block, bytes_per_block) = if fmt == ktx2::Format::R8G8B8A8_SRGB {
            (wgpu::TextureFormat::Rgba8UnormSrgb, 1, 4)
        } else if fmt == ktx2::Format::R8G8B8A8_UNORM {
            (wgpu::TextureFormat::Rgba8Unorm, 1, 4)
        } else if fmt == ktx2::Format::BC7_SRGB_BLOCK && self.bc {
            (wgpu::TextureFormat::Bc7RgbaUnormSrgb, 4, 16)
        } else if fmt == ktx2::Format::BC7_UNORM_BLOCK && self.bc {
            (wgpu::TextureFormat::Bc7RgbaUnorm, 4, 16)
        } else if fmt == ktx2::Format::R16G16B16A16_SFLOAT {
            // Linear HDR radiance (environment maps): filterable everywhere, no feature needed.
            (wgpu::TextureFormat::Rgba16Float, 1, 8)
        } else if fmt == ktx2::Format::E5B9G9R9_UFLOAT_PACK32 {
            (wgpu::TextureFormat::Rgb9e5Ufloat, 1, 4)
        } else {
            return Err(ImageError::Ktx2(format!("unsupported format {fmt:?}")));
        };
        let zstd = match header.supercompression_scheme {
            None => false,
            Some(s) if s == ktx2::SupercompressionScheme::Zstandard => true,
            Some(s) => return Err(ImageError::Ktx2(format!("unsupported supercompression {s:?}"))),
        };
        let mips = header.level_count.max(1);
        let texture = device.create_texture(&wgpu::TextureDescriptor {
            label: Some(label),
            size: wgpu::Extent3d {
                width: w.div_ceil(block) * block,
                height: h.div_ceil(block) * block,
                depth_or_array_layers: 1,
            },
            mip_level_count: mips,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
            view_formats: &[],
        });
        for (level, data) in reader.levels().enumerate() {
            let raw: Vec<u8> = if zstd {
                let mut out = Vec::with_capacity(usize::try_from(data.uncompressed_byte_length).unwrap_or(0));
                ruzstd::decoding::StreamingDecoder::new(data.data)
                    .map_err(|e| ImageError::Ktx2(e.to_string()))?
                    .read_to_end(&mut out)
                    .map_err(|e| ImageError::Ktx2(e.to_string()))?;
                out
            } else {
                data.data.to_vec()
            };
            let lw = (w >> level).max(1);
            let lh = (h >> level).max(1);
            let blocks_w = lw.div_ceil(block);
            let blocks_h = lh.div_ceil(block);
            let needed = (blocks_w * blocks_h * bytes_per_block) as usize;
            if raw.len() < needed {
                return Err(ImageError::Ktx2(format!("level {level} is truncated")));
            }
            queue.write_texture(
                wgpu::TexelCopyTextureInfo {
                    texture: &texture,
                    mip_level: level as u32,
                    origin: wgpu::Origin3d::ZERO,
                    aspect: wgpu::TextureAspect::All,
                },
                &raw[..needed],
                wgpu::TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(blocks_w * bytes_per_block),
                    rows_per_image: Some(blocks_h),
                },
                wgpu::Extent3d {
                    width: blocks_w * block,
                    height: blocks_h * block,
                    depth_or_array_layers: 1,
                },
            );
        }
        let view = texture.create_view(&wgpu::TextureViewDescriptor::default());
        Ok(self.push(device, Some(texture), &view, (w, h), (w, h), mips, !premultiplied))
    }

    /// Uploads straight-alpha sRGB RGBA8 pixels (premultiplied in linear light, with mips).
    pub fn upload_rgba8(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        width: u32,
        height: u32,
        rgba: &[u8],
        label: &str,
    ) -> ImageId {
        let premul = premultiply_srgb8(rgba);
        self.upload_premultiplied_srgb8(device, queue, width, height, &premul, label)
    }

    /// Uploads premultiplied sRGB-encoded RGBA8 pixels (tiny-skia's layout) with mips.
    pub fn upload_premultiplied_srgb8(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        width: u32,
        height: u32,
        premul: &[u8],
        label: &str,
    ) -> ImageId {
        let chain = MipChain::from_premultiplied(width, height, premul.to_vec(), u32::MAX);
        self.upload_chain(device, queue, &chain, label)
    }

    /// Uploads a [`MipChain`] that was built without a device (on any thread, by
    /// [`decode_png_mips`]): one texture holding the chain's levels, sized as its largest level.
    /// The calling thread only creates the texture and copies the texels. A host that must not
    /// spend that long in one frame spreads the same work over several
    /// ([`crate::logo::DialLoader`]).
    ///
    /// # Errors
    /// [`ImageError::Size`] when the image is larger than the device allows, or the store is full.
    pub fn upload_mips(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        chain: &MipChain,
        label: &str,
    ) -> Result<ImageId, ImageError> {
        let mut upload = None;
        loop {
            if let Some(image) = self.upload_step(device, queue, &mut upload, chain, label)? {
                return Ok(image);
            }
        }
    }

    /// One step of uploading `chain`, for a host that spreads an image over several frames. The
    /// first call (with `upload` empty) only creates the texture. Each later call copies one
    /// slice of one level, at most [`UPLOAD_STEP_BYTES`] and at least one row. The call that
    /// copies the last slice adds the image to the store and returns its id, and empties
    /// `upload`; until then nothing can draw the texture. Pass the same `upload` and `chain` each
    /// time: a `chain` of another shape than the one the upload began with starts again.
    ///
    /// The texels end up the same as from one whole-level write per level.
    ///
    /// # Errors
    /// [`ImageError::Size`] from the first call, when the image is larger than the device allows
    /// or the store is full. `upload` is empty after an error.
    pub(crate) fn upload_step(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        upload: &mut Option<MipUpload>,
        chain: &MipChain,
        label: &str,
    ) -> Result<Option<ImageId>, ImageError> {
        let (width, height) = chain.size();
        if !upload.as_ref().is_some_and(|state| state.fits(chain)) {
            *upload = None;
            self.check_size(width, height)?;
        }
        let Some(texture) = copy_step(device, queue, upload, chain, label, UPLOAD_STEP_BYTES) else {
            return Ok(None);
        };
        Ok(Some(self.push_chain(device, texture, chain)))
    }

    fn upload_chain(&mut self, device: &wgpu::Device, queue: &wgpu::Queue, chain: &MipChain, label: &str) -> ImageId {
        let texture = whole_texture(device, queue, chain, label);
        self.push_chain(device, texture, chain)
    }

    /// Adds the texture that holds `chain`.
    fn push_chain(&mut self, device: &wgpu::Device, texture: wgpu::Texture, chain: &MipChain) -> ImageId {
        let view = texture.create_view(&wgpu::TextureViewDescriptor::default());
        let mips = chain.len().max(1) as u32;
        let image = self.push(
            device,
            Some(texture),
            &view,
            chain.size(),
            chain.source_size(),
            mips,
            false,
        );
        if let Some(e) = self.entries.get_mut(image.0 as usize) {
            e.own_colour = chain.keeps_colour();
        }
        image
    }

    /// Registers a view owned elsewhere (linear premultiplied, e.g. the fluid dye) so paints
    /// can sample it. Call [`Images::replace_view`] if the view is recreated.
    pub fn register_view(&mut self, device: &wgpu::Device, view: &wgpu::TextureView, size: (u32, u32)) -> ImageId {
        self.push(device, None, view, size, size, 1, false)
    }

    /// Points an existing image slot at a new view.
    pub fn replace_view(&mut self, device: &wgpu::Device, id: ImageId, view: &wgpu::TextureView, size: (u32, u32)) {
        let bind_group = self.make_bind_group(device, view);
        if let Some(e) = self.entries.get_mut(id.0 as usize) {
            e.bind_group = bind_group;
            e.size = size;
            e.source = size;
            e.mips = 1;
            e._texture = None;
        }
    }

    fn check_size(&self, w: u32, h: u32) -> Result<(), ImageError> {
        if w == 0 || h == 0 || w > self.max_dim || h > self.max_dim || self.entries.len() >= MAX_IMAGES {
            return Err(ImageError::Size {
                width: w,
                height: h,
                max: self.max_dim,
            });
        }
        Ok(())
    }

    fn make_bind_group(&self, device: &wgpu::Device, view: &wgpu::TextureView) -> wgpu::BindGroup {
        device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("fh6-kit image"),
            layout: &self.layout,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: wgpu::BindingResource::TextureView(view),
            }],
        })
    }

    fn push(
        &mut self,
        device: &wgpu::Device,
        texture: Option<wgpu::Texture>,
        view: &wgpu::TextureView,
        size: (u32, u32),
        source: (u32, u32),
        mips: u32,
        straight: bool,
    ) -> ImageId {
        let bind_group = self.make_bind_group(device, view);
        self.entries.push(Entry {
            _texture: texture,
            bind_group,
            size,
            source,
            mips,
            straight,
            own_colour: false,
        });
        ImageId((self.entries.len() - 1) as u32)
    }
}

/// The most texel bytes one step of a spread-out upload copies (a 512 px wide band of 64 rows).
/// It bounds the copy in one step, and with it the number of steps: 11 to 19 for the pack's brand
/// dials. On the PC's DX12 card the steps of a 13-slice dial averaged 0.1 ms and the slowest
/// took 0.14 ms, although six of those slices are under 2 KiB: the call's fixed cost counts for
/// more than the bytes it copies. See [`crate::logo::DialLoader`].
pub const UPLOAD_STEP_BYTES: usize = 128 << 10;

/// The same for the pictures of a dash ([`Images::arrive`]), which are up to 85 MiB: a step this
/// size copies more for its fixed cost, and the caller bounds how long a frame spends on them.
const PICTURE_STEP_BYTES: usize = 1 << 20;

/// A texture being filled from a [`MipChain`] one slice per step ([`Images::upload_step`]). It is
/// not an image yet.
#[derive(Debug)]
pub(crate) struct MipUpload {
    texture: wgpu::Texture,
    /// The next slice: its level, and its first row in that level.
    level: usize,
    row: u32,
}

impl MipUpload {
    /// Whether the texture has `chain`'s shape (it was begun for it).
    fn fits(&self, chain: &MipChain) -> bool {
        (self.texture.width(), self.texture.height()) == chain.size()
            && self.texture.mip_level_count() as usize == chain.len()
    }
}

/// Some whole rows of one level of a [`MipChain`]: what one upload step copies.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Slice<'a> {
    level: usize,
    /// The first row, and how many.
    row: u32,
    rows: u32,
    width: u32,
    texels: &'a [u8],
}

/// One step of copying `chain` to the card: the first (with `upload` empty, or begun for a chain of
/// another shape) only creates the texture, and each later one copies a slice of at most
/// `step_bytes`. Returns the texture, and empties `upload`, once its last slice is in.
fn copy_step(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    upload: &mut Option<MipUpload>,
    chain: &MipChain,
    label: &str,
    step_bytes: usize,
) -> Option<wgpu::Texture> {
    let state = match upload {
        Some(state) if state.fits(chain) => state,
        _ => {
            *upload = Some(MipUpload {
                texture: chain_texture(device, chain, label),
                level: 0,
                row: 0,
            });
            return None;
        }
    };
    if let Some(slice) = chain.next_slice(state.level, state.row, step_bytes) {
        write_rows(queue, &state.texture, &slice);
        state.level = slice.level;
        state.row = slice.row + slice.rows;
    }
    if chain.next_slice(state.level, state.row, step_bytes).is_some() {
        return None;
    }
    upload.take().map(|done| done.texture)
}

/// The texture of `chain` with every level in it.
fn whole_texture(device: &wgpu::Device, queue: &wgpu::Queue, chain: &MipChain, label: &str) -> wgpu::Texture {
    let texture = chain_texture(device, chain, label);
    for (level, (width, rows, texels)) in chain.levels.iter().enumerate() {
        let whole = Slice {
            level,
            row: 0,
            rows: *rows,
            width: *width,
            texels,
        };
        write_rows(queue, &texture, &whole);
    }
    texture
}

/// Copies `slice` into its level of `texture`.
fn write_rows(queue: &wgpu::Queue, texture: &wgpu::Texture, slice: &Slice<'_>) {
    queue.write_texture(
        wgpu::TexelCopyTextureInfo {
            texture,
            mip_level: slice.level as u32,
            origin: wgpu::Origin3d {
                x: 0,
                y: slice.row,
                z: 0,
            },
            aspect: wgpu::TextureAspect::All,
        },
        slice.texels,
        wgpu::TexelCopyBufferLayout {
            offset: 0,
            bytes_per_row: Some(slice.width * 4),
            rows_per_image: Some(slice.rows),
        },
        wgpu::Extent3d {
            width: slice.width,
            height: slice.rows,
            depth_or_array_layers: 1,
        },
    );
}

/// The levels of a full mip chain, down to 1 x 1.
fn mip_count(width: u32, height: u32) -> u32 {
    width.max(height).max(1).ilog2() + 1
}

/// What the texels of a full mip chain take, about.
fn chain_bytes(width: u32, height: u32) -> usize {
    width as usize * height as usize * 4 * 4 / 3
}

/// The empty texture for `chain`: its largest level's size, with all its levels.
fn chain_texture(device: &wgpu::Device, chain: &MipChain, label: &str) -> wgpu::Texture {
    let (width, height) = chain.size();
    device.create_texture(&wgpu::TextureDescriptor {
        label: Some(label),
        size: wgpu::Extent3d {
            width,
            height,
            depth_or_array_layers: 1,
        },
        mip_level_count: chain.len().max(1) as u32,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: wgpu::TextureFormat::Rgba8UnormSrgb,
        usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
        view_formats: &[],
    })
}

/// How much more light a picture in its own colour ([`MipChain::in_own_colour`]) has than the ink
/// that would paint another picture in its place. Most dashes print a car's logo at about 0.19,
/// where a pearl is dull metal; three times that is white and stands no stronger at the glance
/// than a small reading (Lead · Design, 2026-12-22, on Liquid Glass: 0.59 of the file's light,
/// 5.5:1). A share of the ink and not a fixed light, so the logo goes down with its ink.
pub const OWN_COLOUR_LIGHT: f32 = 3.0;
/// The most light a picture in its own colour is drawn with, as a share of the light in its file.
pub const OWN_COLOUR_MOST: f32 = 0.75;

/// The tint that draws a picture in its own colour where `ink` would paint another: no hue, and
/// [`OWN_COLOUR_LIGHT`] times the light `ink` shows, at most `most`. An ink can be dim by its
/// opacity (the labels' white at 0.47): what the picture may not have in light it then gets in
/// opacity, counted as the overlay's clear pixels show it (`E(ink) * a`, blended encoded by the
/// desktop, ADR 0001). The dark copies behind a logo (an engraved shadow, a keyline) stay dark, at
/// the opacity they have.
pub(crate) fn light_of(ink: Color, most: f32) -> Color {
    let wanted = ink.luminance() * OWN_COLOUR_LIGHT;
    let light = wanted.min(most);
    let alpha = if light > 0.0 && light < wanted {
        linear_to_srgb((srgb_to_linear(ink.a) * wanted / light).min(1.0))
    } else {
        ink.a
    };
    Color::linear(light, light, light, alpha)
}

/// Premultiplied sRGB RGBA8 texels and their mip chain, built without a device and uploaded by
/// [`Images::upload_mips`]. A loader builds it on a worker thread ([`decode_png_mips`]), so the
/// render thread only copies the levels.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MipChain {
    /// Each level's width, height and texels, the largest first, down to 1 x 1.
    levels: Vec<(u32, u32, Vec<u8>)>,
    /// The size of the picture the chain was built from, which is larger than the first kept
    /// level when levels were left out.
    source: (u32, u32),
    /// Drawn in its own colour ([`MipChain::in_own_colour`]).
    own_colour: bool,
}

impl MipChain {
    /// The chain of `premul` (premultiplied sRGB RGBA8 of `width` x `height`; a zero side counts
    /// as 1), each level a 2x2 box filter of the one above in linear light, down to 1 x 1. A level
    /// whose longer side is over `max_side` is built, because the next level comes from it, but
    /// not kept: every kept level is the same texels as in the full chain. The 1 x 1 level is
    /// always kept.
    fn from_premultiplied(width: u32, height: u32, premul: Vec<u8>, max_side: u32) -> Self {
        let (width, height) = (width.max(1), height.max(1));
        let count = mip_count(width, height);
        let mut levels = Vec::with_capacity(count as usize);
        let mut current = (width, height, premul);
        for mip in 0..count {
            let next = (mip + 1 < count).then(|| downsample_srgb8(&current.2, current.0, current.1));
            if current.0.max(current.1) <= max_side || next.is_none() {
                levels.push(current);
            }
            match next {
                Some(level) => current = level,
                None => break,
            }
        }
        Self {
            levels,
            source: (width, height),
            own_colour: false,
        }
    }

    /// The same picture, to be drawn in its own colour: a logo whose colour is part of it (TJX's
    /// pearl), where a maker's white logo takes the dash's ink. A paint's tint keeps two things
    /// to say about it: its opacity, and how light the ink is that it stands in for. The picture
    /// shows [`OWN_COLOUR_LIGHT`] times the light of that ink, at most [`OWN_COLOUR_MOST`].
    #[must_use]
    pub fn in_own_colour(mut self) -> Self {
        self.own_colour = true;
        self
    }

    /// Whether it is drawn in its own colour ([`MipChain::in_own_colour`]).
    #[must_use]
    pub fn keeps_colour(&self) -> bool {
        self.own_colour
    }

    /// The size of the largest kept level, which is the texture's size.
    #[must_use]
    pub fn size(&self) -> (u32, u32) {
        self.levels.first().map_or((1, 1), |&(w, h, _)| (w, h))
    }

    /// The size of the picture the chain was built from: what to lay the image out by
    /// ([`Images::source_size`]).
    #[must_use]
    pub fn source_size(&self) -> (u32, u32) {
        self.source
    }

    /// The next slice to upload, at or after `row` of `level`: as many whole rows of one level
    /// as fit in `step_bytes`, and at least one. `None` after the last level.
    fn next_slice(&self, mut level: usize, mut row: u32, step_bytes: usize) -> Option<Slice<'_>> {
        loop {
            let (width, height, texels) = self.levels.get(level)?;
            if row >= *height {
                level += 1;
                row = 0;
                continue;
            }
            let row_bytes = *width as usize * 4;
            let rows = ((step_bytes / row_bytes.max(1)).max(1) as u32).min(height - row);
            let start = row as usize * row_bytes;
            let texels = texels.get(start..start + rows as usize * row_bytes)?;
            return Some(Slice {
                level,
                row,
                width: *width,
                rows,
                texels,
            });
        }
    }

    /// The number of kept levels.
    #[must_use]
    pub fn len(&self) -> usize {
        self.levels.len()
    }

    /// Never true: a chain always keeps its 1 x 1 level.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.levels.is_empty()
    }

    /// The bytes of all kept levels: what the texture takes in video memory.
    #[must_use]
    pub fn byte_len(&self) -> usize {
        self.levels.iter().map(|(_, _, texels)| texels.len()).sum()
    }
}

/// The width and height in a PNG's header, read without decoding the image.
///
/// # Errors
/// [`ImageError::Png`] when the header is malformed.
pub fn png_size(bytes: &[u8]) -> Result<(u32, u32), ImageError> {
    header_size(std::io::Cursor::new(bytes))
}

/// [`png_size`] of the file at `path`, of which only the header is read.
fn png_file_size(path: &Path) -> Result<(u32, u32), ImageError> {
    let file = std::fs::File::open(path).map_err(|source| ImageError::Io {
        path: path.display().to_string(),
        source,
    })?;
    header_size(std::io::BufReader::new(file))
}

fn header_size(png: impl std::io::BufRead + std::io::Seek) -> Result<(u32, u32), ImageError> {
    let reader = png::Decoder::new(png)
        .read_info()
        .map_err(|e| ImageError::Png(e.to_string()))?;
    let info = reader.info();
    Ok((info.width, info.height))
}

/// Decodes any PNG into a premultiplied [`MipChain`] whose largest kept level is at most
/// `max_side` on its longer side (`u32::MAX` keeps every level). Needs no device, so it can run
/// on any thread.
///
/// # Errors
/// [`ImageError::Png`] on malformed input.
pub fn decode_png_mips(bytes: &[u8], max_side: u32) -> Result<MipChain, ImageError> {
    let (w, h, rgba) = decode_png(bytes)?;
    Ok(MipChain::from_premultiplied(w, h, premultiply_srgb8(&rgba), max_side))
}

/// Decodes any PNG into straight-alpha sRGB RGBA8.
///
/// # Errors
/// [`ImageError::Png`] on malformed input.
pub fn decode_png(bytes: &[u8]) -> Result<(u32, u32, Vec<u8>), ImageError> {
    let mut decoder = png::Decoder::new(std::io::Cursor::new(bytes));
    decoder.set_transformations(png::Transformations::normalize_to_color8());
    let mut reader = decoder.read_info().map_err(|e| ImageError::Png(e.to_string()))?;
    let mut buf = vec![0; reader.output_buffer_size()];
    let info = reader
        .next_frame(&mut buf)
        .map_err(|e| ImageError::Png(e.to_string()))?;
    let (w, h) = (info.width, info.height);
    let px = (w * h) as usize;
    let src = &buf[..info.buffer_size()];
    let rgba = match info.color_type {
        png::ColorType::Rgba => src.to_vec(),
        png::ColorType::Rgb => src.chunks_exact(3).flat_map(|p| [p[0], p[1], p[2], 255]).collect(),
        png::ColorType::GrayscaleAlpha => src.chunks_exact(2).flat_map(|p| [p[0], p[0], p[0], p[1]]).collect(),
        png::ColorType::Grayscale => src.iter().flat_map(|&g| [g, g, g, 255]).collect(),
        png::ColorType::Indexed => return Err(ImageError::Png("palette not expanded".into())),
    };
    if rgba.len() != px * 4 {
        return Err(ImageError::Png("unexpected buffer size".into()));
    }
    Ok((w, h, rgba))
}

/// Rasterises an SVG to premultiplied sRGB RGBA8 at `size` (aspect kept, centred).
///
/// # Errors
/// [`ImageError::Svg`] when parsing fails or the size is zero.
pub fn rasterize_svg(bytes: &[u8], size: Option<(u32, u32)>) -> Result<(u32, u32, Vec<u8>), ImageError> {
    use resvg::{tiny_skia, usvg};
    let tree = usvg::Tree::from_data(bytes, &usvg::Options::default()).map_err(|e| ImageError::Svg(e.to_string()))?;
    let natural = tree.size();
    let (w, h) = size.unwrap_or((natural.width().ceil() as u32, natural.height().ceil() as u32));
    let mut pixmap =
        tiny_skia::Pixmap::new(w.max(1), h.max(1)).ok_or_else(|| ImageError::Svg(format!("bad size {w}x{h}")))?;
    let k = (w as f32 / natural.width()).min(h as f32 / natural.height());
    let dx = (w as f32 - natural.width() * k) * 0.5;
    let dy = (h as f32 - natural.height() * k) * 0.5;
    resvg::render(
        &tree,
        tiny_skia::Transform::from_scale(k, k).post_translate(dx, dy),
        &mut pixmap.as_mut(),
    );
    Ok((pixmap.width(), pixmap.height(), pixmap.take()))
}

/// The linear value of each 8-bit sRGB code.
fn srgb8_to_linear_table() -> [f32; 256] {
    let mut table = [0.0_f32; 256];
    for (code, v) in table.iter_mut().enumerate() {
        *v = srgb_to_linear(code as f32 / 255.0);
    }
    table
}

/// Straight sRGB RGBA8 to premultiplied (in linear light), re-encoded as sRGB RGBA8. Opaque
/// and empty pixels need no arithmetic, which is most of a 4K plate.
#[must_use]
pub fn premultiply_srgb8(rgba: &[u8]) -> Vec<u8> {
    let linear = srgb8_to_linear_table();
    let mut out = Vec::with_capacity(rgba.len());
    for p in rgba.chunks_exact(4) {
        match p[3] {
            255 => out.extend_from_slice(p),
            0 => out.extend_from_slice(&[0, 0, 0, 0]),
            alpha => {
                let a = f32::from(alpha) / 255.0;
                let enc = |c: u8| (linear_to_srgb(linear[usize::from(c)] * a) * 255.0).round() as u8;
                out.extend_from_slice(&[enc(p[0]), enc(p[1]), enc(p[2]), alpha]);
            }
        }
    }
    out
}

/// Halves a premultiplied sRGB RGBA8 image with a 2x2 box filter in linear light.
fn downsample_srgb8(src: &[u8], w: u32, h: u32) -> (u32, u32, Vec<u8>) {
    let (nw, nh) = ((w / 2).max(1), (h / 2).max(1));
    let linear = srgb8_to_linear_table();
    let mut out = vec![0u8; (nw * nh * 4) as usize];
    let index = |x: u32, y: u32| ((y.min(h - 1) * w + x.min(w - 1)) * 4) as usize;
    for y in 0..nh {
        for x in 0..nw {
            let (sx, sy) = (x * 2, y * 2);
            let taps = [
                index(sx, sy),
                index(sx + 1, sy),
                index(sx, sy + 1),
                index(sx + 1, sy + 1),
            ];
            let o = ((y * nw + x) * 4) as usize;
            for c in 0..4 {
                let codes = taps.map(|i| src[i + c]);
                out[o + c] = if codes[0] == codes[1] && codes[0] == codes[2] && codes[0] == codes[3] {
                    // Four equal texels average to themselves (flat areas need no arithmetic).
                    codes[0]
                } else {
                    let value = |code: u8| {
                        if c == 3 {
                            f32::from(code) / 255.0
                        } else {
                            linear[usize::from(code)]
                        }
                    };
                    let v = (value(codes[0]) + value(codes[1]) + value(codes[2]) + value(codes[3])) * 0.25;
                    let v = if c == 3 { v } else { linear_to_srgb(v) };
                    (v.clamp(0.0, 1.0) * 255.0).round() as u8
                };
            }
        }
    }
    (nw, nh, out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn premultiply_keeps_opaque_and_zeroes_transparent() {
        let out = premultiply_srgb8(&[200, 100, 50, 255, 200, 100, 50, 0]);
        assert_eq!(&out[..4], &[200, 100, 50, 255]);
        assert_eq!(&out[4..], &[0, 0, 0, 0]);
    }

    #[test]
    fn downsample_halves() {
        let src = vec![255u8; 4 * 4 * 4];
        let (w, h, out) = downsample_srgb8(&src, 4, 4);
        assert_eq!((w, h), (2, 2));
        assert!(out.iter().all(|v| *v == 255));
    }

    /// The arithmetic the fast paths skip: every pixel through decode, scale and encode.
    fn premultiply_slow(rgba: &[u8]) -> Vec<u8> {
        rgba.chunks_exact(4)
            .flat_map(|p| {
                let a = f32::from(p[3]) / 255.0;
                let enc = |c: u8| (linear_to_srgb(srgb_to_linear(f32::from(c) / 255.0) * a) * 255.0).round() as u8;
                [enc(p[0]), enc(p[1]), enc(p[2]), p[3]]
            })
            .collect()
    }

    fn downsample_slow(src: &[u8], w: u32, h: u32) -> Vec<u8> {
        let (nw, nh) = ((w / 2).max(1), (h / 2).max(1));
        let mut out = vec![0u8; (nw * nh * 4) as usize];
        let at = |x: u32, y: u32, c: usize| -> f32 {
            let v = f32::from(src[((y.min(h - 1) * w + x.min(w - 1)) * 4) as usize + c]) / 255.0;
            if c == 3 {
                v
            } else {
                srgb_to_linear(v)
            }
        };
        for y in 0..nh {
            for x in 0..nw {
                for c in 0..4 {
                    let (sx, sy) = (x * 2, y * 2);
                    let v = (at(sx, sy, c) + at(sx + 1, sy, c) + at(sx, sy + 1, c) + at(sx + 1, sy + 1, c)) * 0.25;
                    let v = if c == 3 { v } else { linear_to_srgb(v) };
                    out[((y * nw + x) * 4) as usize + c] = (v.clamp(0.0, 1.0) * 255.0).round() as u8;
                }
            }
        }
        out
    }

    #[test]
    fn the_fast_paths_change_no_pixel() {
        // Every code survives decode and encode, which is what the opaque and flat paths rely on.
        for code in 0..=255u8 {
            let back = (linear_to_srgb(srgb_to_linear(f32::from(code) / 255.0)) * 255.0).round() as u8;
            assert_eq!(back, code);
        }
        // Pseudo-random texels with opaque, empty, partial and flat runs (odd sizes too).
        let mut state = 0x2545_F491_4F6C_DD1D_u64;
        let mut next = || {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            (state >> 32) as u8
        };
        for (w, h) in [(8u32, 8u32), (7, 5), (1, 4), (16, 2)] {
            let mut px = Vec::with_capacity((w * h * 4) as usize);
            for i in 0..w * h {
                let alpha = match i % 5 {
                    0 => 255,
                    1 => 0,
                    _ => next(),
                };
                let grey = next();
                if i % 3 == 0 {
                    px.extend_from_slice(&[grey, grey, grey, alpha]);
                } else {
                    px.extend_from_slice(&[next(), next(), 200, alpha]);
                }
            }
            let premul = premultiply_srgb8(&px);
            assert_eq!(premul, premultiply_slow(&px), "premultiply {w}x{h}");
            let (nw, nh, mip) = downsample_srgb8(&premul, w, h);
            assert_eq!((nw, nh), ((w / 2).max(1), (h / 2).max(1)));
            assert_eq!(mip, downsample_slow(&premul, w, h), "mip of {w}x{h}");
        }
    }

    #[test]
    fn svg_rasterises_with_aspect() {
        let svg = br##"<svg xmlns="http://www.w3.org/2000/svg" width="20" height="10"><rect width="20" height="10" fill="#ff0000"/></svg>"##;
        let (w, h, px) = rasterize_svg(svg, Some((40, 40))).expect("svg");
        assert_eq!((w, h), (40, 40));
        let row = (20 * 40 * 4) as usize;
        assert_eq!(&px[row..row + 4], &[255, 0, 0, 255], "centre band is red");
        assert_eq!(px[3], 0, "letterbox top is transparent");
    }

    /// Pseudo-random premultiplied-looking texels (any bytes do for the chain's bookkeeping).
    fn noise(w: u32, h: u32) -> Vec<u8> {
        let mut state = 0x9E37_79B9_7F4A_7C15_u64;
        (0..w * h * 4)
            .map(|_| {
                state ^= state << 13;
                state ^= state >> 7;
                state ^= state << 17;
                (state >> 40) as u8
            })
            .collect()
    }

    #[test]
    fn a_full_chain_halves_down_to_one_texel() {
        for (w, h, count) in [(64u32, 16u32, 7usize), (37, 5, 6), (1, 1, 1), (1, 9, 4)] {
            let chain = MipChain::from_premultiplied(w, h, noise(w, h), u32::MAX);
            assert_eq!(chain.len(), count, "{w}x{h}");
            assert_eq!(chain.size(), (w, h));
            assert_eq!(
                chain.levels.last().map(|l| (l.0, l.1)),
                Some((1, 1)),
                "{w}x{h} ends at 1 x 1"
            );
            let bytes: usize = chain.levels.iter().map(|l| (l.0 * l.1 * 4) as usize).sum();
            assert_eq!(chain.byte_len(), bytes);
        }
    }

    #[test]
    fn a_capped_chain_keeps_the_full_chains_own_levels() {
        for (w, h, cap, skipped) in [
            (64u32, 16u32, 16u32, 2usize),
            (37, 5, 20, 1),
            (1024, 90, 512, 1),
            (8, 8, 8, 0),
        ] {
            let full = MipChain::from_premultiplied(w, h, noise(w, h), u32::MAX);
            let capped = MipChain::from_premultiplied(w, h, noise(w, h), cap);
            assert_eq!(capped.levels, full.levels[skipped..], "{w}x{h} capped at {cap}");
            assert!(capped.size().0.max(capped.size().1) <= cap);
        }
        // A cap below one texel still keeps the 1 x 1 level, so the texture is never empty.
        let tiny = MipChain::from_premultiplied(16, 4, noise(16, 4), 0);
        assert_eq!(tiny.len(), 1);
        assert_eq!(tiny.size(), (1, 1));
        assert!(!tiny.is_empty());
    }

    #[test]
    fn a_capped_chain_remembers_the_size_of_its_picture() {
        // A wordmark dial with an odd height: the 512 px level is 47 rows, not 47.5.
        let capped = MipChain::from_premultiplied(1024, 95, noise(1024, 95), 512);
        assert_eq!(capped.size(), (512, 47));
        assert_eq!(capped.source_size(), (1024, 95), "what the logo zone is laid out by");
        let full = MipChain::from_premultiplied(1024, 95, noise(1024, 95), u32::MAX);
        assert_eq!(full.size(), full.source_size());
    }

    #[test]
    fn the_slices_of_a_chain_are_every_row_once_in_order_within_the_step_size() {
        for (w, h) in [
            (512u32, 512u32),
            (512, 47),
            (47, 512),
            (1024, 3),
            (3, 5),
            (1, 1),
            (40_000, 2),
        ] {
            let chain = MipChain::from_premultiplied(w, h, noise(w, h), u32::MAX);
            let mut copied = vec![Vec::new(); chain.len()];
            let (mut level, mut row, mut steps) = (0usize, 0u32, 0usize);
            while let Some(slice) = chain.next_slice(level, row, UPLOAD_STEP_BYTES) {
                assert!(slice.rows > 0, "{w}x{h}: a slice with no rows would never end");
                assert!(slice.level == level || (slice.level == level + 1 && slice.row == 0));
                assert!(
                    slice.rows == 1 || slice.texels.len() <= UPLOAD_STEP_BYTES,
                    "{w}x{h}: a slice of {} bytes",
                    slice.texels.len()
                );
                assert_eq!(slice.texels.len(), (slice.width * slice.rows * 4) as usize);
                assert_eq!(
                    copied[slice.level].len(),
                    (slice.row * slice.width * 4) as usize,
                    "{w}x{h}: the rows of level {} in order, none skipped",
                    slice.level
                );
                copied[slice.level].extend_from_slice(slice.texels);
                (level, row) = (slice.level, slice.row + slice.rows);
                steps += 1;
            }
            for (i, (_, _, texels)) in chain.levels.iter().enumerate() {
                assert!(copied[i] == *texels, "{w}x{h}: level {i} is copied whole");
            }
            match (w, h) {
                // The largest dial: 8 slices of 64 rows, 2 of 128, then a slice for each of the
                // 8 smaller levels.
                (512, 512) => assert_eq!(steps, 18),
                // A row wider than the step size still goes, a row at a time.
                (40_000, 2) => assert_eq!(steps, 2 + chain.len() - 1),
                _ => {}
            }
        }
        let chain = MipChain::from_premultiplied(8, 8, noise(8, 8), u32::MAX);
        let after = |level, row| {
            chain
                .next_slice(level, row, UPLOAD_STEP_BYTES)
                .map(|s| (s.level, s.row))
        };
        assert_eq!(after(chain.len(), 0), None, "nothing after the last level");
        assert_eq!(after(0, 8), Some((1, 0)));
    }

    #[test]
    fn the_header_gives_the_size_and_the_chain_is_premultiplied() {
        let mut bytes = Vec::new();
        {
            let mut enc = png::Encoder::new(&mut bytes, 4, 2);
            enc.set_color(png::ColorType::Rgba);
            enc.set_depth(png::BitDepth::Eight);
            let mut w = enc.write_header().expect("header");
            let mut px = [255u8; 4 * 2 * 4];
            px[3] = 0; // the first texel is transparent white
            w.write_image_data(&px).expect("data");
        }
        assert_eq!(png_size(&bytes).expect("header"), (4, 2));
        assert!(png_size(&bytes[..10]).is_err(), "a cut header is an error");
        let chain = decode_png_mips(&bytes, 2).expect("decode");
        assert_eq!(chain.size(), (2, 1), "the 4 px level is over the cap");
        assert_eq!(chain.len(), 2);
        let full = decode_png_mips(&bytes, u32::MAX).expect("decode");
        assert_eq!(
            &full.levels[0].2[..4],
            &[0, 0, 0, 0],
            "transparent texels premultiply to zero"
        );
        assert_eq!(full.levels[1..], chain.levels[..]);
    }

    #[test]
    fn png_round_trip() {
        let mut bytes = Vec::new();
        {
            let mut enc = png::Encoder::new(&mut bytes, 2, 1);
            enc.set_color(png::ColorType::Rgb);
            enc.set_depth(png::BitDepth::Eight);
            let mut w = enc.write_header().expect("header");
            w.write_image_data(&[1, 2, 3, 4, 5, 6]).expect("data");
        }
        let (w, h, rgba) = decode_png(&bytes).expect("decode");
        assert_eq!((w, h), (2, 1));
        assert_eq!(rgba, vec![1, 2, 3, 255, 4, 5, 6, 255]);
    }
}

/// The background on wgpu's no-op device: real files and threads, no card.
#[cfg(test)]
#[cfg(not(target_arch = "wasm32"))]
mod background_tests {
    use super::*;
    use std::future::Future;
    use std::pin::pin;
    use std::task::{Context, Poll, Waker};
    use std::time::{Duration, Instant};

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

    /// A store in the background and a folder for its files, which goes with it.
    struct Store {
        device: wgpu::Device,
        queue: wgpu::Queue,
        images: Images,
        dir: PathBuf,
    }

    impl Store {
        fn new(name: &str) -> Self {
            let mut desc = wgpu::InstanceDescriptor::new_without_display_handle();
            desc.backends = wgpu::Backends::NOOP;
            desc.backend_options.noop.enable = true;
            let instance = wgpu::Instance::new(desc);
            let adapter = block_on(instance.request_adapter(&wgpu::RequestAdapterOptions::default())).unwrap();
            let (device, queue) = block_on(adapter.request_device(&wgpu::DeviceDescriptor::default())).unwrap();
            let mut images = Images::new(&device, &queue);
            images.load_in_background(&device, &queue);
            let dir = std::env::temp_dir().join(format!("fh6-kit-background-{}-{name}", std::process::id()));
            std::fs::create_dir_all(&dir).unwrap();
            Self {
                device,
                queue,
                images,
                dir,
            }
        }

        /// A grey PNG of `w` x `h` in the folder.
        fn png(&self, name: &str, w: u32, h: u32) -> PathBuf {
            let path = self.dir.join(name);
            let mut enc = png::Encoder::new(std::fs::File::create(&path).unwrap(), w, h);
            enc.set_color(png::ColorType::Grayscale);
            enc.set_depth(png::BitDepth::Eight);
            let mut writer = enc.write_header().unwrap();
            writer.write_image_data(&vec![90; (w * h) as usize]).unwrap();
            path
        }

        fn load(&mut self, path: &Path) -> Result<ImageId, ImageError> {
            self.images.load_file(&self.device, &self.queue, path, None)
        }

        /// One frame's share; whether any picture is still to come.
        fn arrive(&mut self, budget_ms: f64) -> bool {
            self.images.arrive(&self.device, &self.queue, budget_ms);
            self.images.is_loading()
        }

        /// The bytes of the pictures that are being read, or wait for the card.
        fn held(&self) -> usize {
            self.images.background.as_ref().map_or(0, |b| b.workers.held())
        }

        /// Frames until nothing is on its way.
        fn settle(&mut self) {
            let started = Instant::now();
            while self.arrive(f64::MAX) {
                assert!(started.elapsed() < Duration::from_secs(20), "a picture never came in");
                std::thread::sleep(Duration::from_millis(1));
            }
        }
    }

    impl Drop for Store {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.dir);
        }
    }

    #[test]
    fn a_picture_is_handed_out_at_once_and_fills_its_place_when_it_is_in() {
        let mut store = Store::new("later");
        let path = store.png("plate.png", 64, 16);
        let plate = store.load(&path).unwrap();
        // What a dash is laid out by is there from the header.
        assert_eq!(store.images.size(plate), Some((64, 16)));
        assert_eq!(store.images.source_size(plate), Some((64, 16)));
        assert_eq!(store.images.mip_count(plate), 7);
        assert!(!store.images.is_in(plate), "only a frame's share brings it in");
        assert_eq!(store.load(&path).unwrap(), plate, "asked for again on its way");
        let count = store.images.len();
        store.settle();
        assert!(store.images.is_in(plate));
        assert_eq!(store.images.len(), count, "it fills the place it was given");
        assert_eq!(store.images.mip_count(plate), 7);
        assert_eq!(store.load(&path).unwrap(), plate);
    }

    #[test]
    fn a_dash_waits_for_its_own_pictures_that_are_not_in() {
        let mut store = Store::new("awaited");
        let paths = ["a.png", "b.png", "c.png"].map(|name| store.png(name, 8, 8));
        let [a, b] = [0, 1].map(|i| store.load(&paths[i]).unwrap());
        assert_eq!(store.images.take_awaited(), [a, b], "the first dash");
        // The next one shares a picture with it, which it loads twice.
        let c = store.load(&paths[2]).unwrap();
        for _ in 0..2 {
            assert_eq!(store.load(&paths[0]).unwrap(), a);
        }
        assert_eq!(store.images.take_awaited(), [c, a]);
        assert_eq!(store.images.take_awaited(), [], "taken");
        store.settle();
        for path in &paths {
            store.load(path).unwrap();
        }
        assert_eq!(store.images.take_awaited(), [], "all in: nothing to wait for");
    }

    #[test]
    fn a_frame_whose_time_is_up_takes_one_step() {
        let mut store = Store::new("steps");
        let path = store.png("map.png", 1024, 1024);
        let map = store.load(&path).unwrap();
        let begun = |s: &Store| {
            s.images
                .background
                .as_ref()
                .is_some_and(|b| b.coming.iter().any(|c| c.upload.is_some()))
        };
        let started = Instant::now();
        while !begun(&store) {
            assert!(store.arrive(0.0));
            assert!(started.elapsed() < Duration::from_secs(20), "never decoded");
        }
        // The texture is there. 4 MiB in 1 MiB slices, then the ten smaller levels.
        for step in 1..=14 {
            assert!(!store.images.is_in(map), "in after {step} steps");
            assert_eq!(store.arrive(0.0), step < 14, "step {step}");
        }
        assert!(store.images.is_in(map));
    }

    #[test]
    fn a_file_that_cannot_be_decoded_is_not_waited_for() {
        let mut store = Store::new("broken");
        let path = store.png("cut.png", 300, 300);
        let whole = std::fs::read(&path).unwrap();
        std::fs::write(&path, &whole[..whole.len() * 2 / 3]).unwrap();
        let cut = store.load(&path).unwrap();
        assert_eq!(store.images.take_awaited(), [cut], "its header is fine");
        assert!(!store.images.has_failed(cut), "nobody has read it");
        store.settle();
        assert!(store.images.is_in(cut), "nothing more will come of it");
        assert!(store.images.has_failed(cut));
        // Whoever asks again is told at once, and draws what it draws without the picture.
        for _ in 0..2 {
            assert!(matches!(store.load(&path), Err(ImageError::Png(_))));
        }
        assert_eq!(store.held(), 0, "it took no room for longer than it was read");
        // Until the file is another one.
        std::fs::write(&path, &whole).unwrap();
        let mended = store.load(&path).unwrap();
        store.settle();
        assert!(!store.images.has_failed(mended));
        // What the header tells already is an error at once.
        std::fs::write(store.dir.join("text.png"), "not a picture").unwrap();
        assert!(matches!(
            store.load(&store.dir.join("text.png")),
            Err(ImageError::Png(_))
        ));
        assert!(matches!(
            store.load(&store.dir.join("none.png")),
            Err(ImageError::Io { .. })
        ));
    }

    /// Back at a dash that was passed: its pictures come before those of the dashes after it.
    #[test]
    fn a_picture_asked_for_again_does_not_wait_behind_the_others() {
        let mut store = Store::new("again");
        let paths: Vec<PathBuf> = (0..12).map(|i| store.png(&format!("{i}.png"), 1024, 1024)).collect();
        let ids: Vec<ImageId> = paths.iter().map(|path| store.load(path).unwrap()).collect();
        // The threads have begun the first ones; this one lies beneath seven others.
        let again = 4;
        assert_eq!(store.load(&paths[again]).unwrap(), ids[again]);
        let started = Instant::now();
        while !store.images.is_in(ids[again]) {
            store.arrive(0.0);
            assert!(started.elapsed() < Duration::from_secs(20), "it never came in");
        }
        let left = ids.iter().filter(|&&id| !store.images.is_in(id)).count();
        assert!(left > 5, "it came in with the last {left} of 12");
        store.settle();
        assert_eq!(store.held(), 0, "every picture on the card gave its room back");
    }

    #[test]
    fn a_picture_of_another_kind_loads_at_once() {
        let mut store = Store::new("svg");
        let path = store.dir.join("mark.svg");
        std::fs::write(
            &path,
            r#"<svg xmlns="http://www.w3.org/2000/svg" width="20" height="10"/>"#,
        )
        .unwrap();
        let mark = store.load(&path).unwrap();
        assert!(store.images.is_in(mark));
        assert_eq!(store.images.take_awaited(), []);
        assert!(!store.arrive(f64::MAX), "nothing is on its way");
    }
}
