//! PaganiHorologerie's bespoke assets (`assets/clusters/pagani_horologerie/`, ledger
//! `assets/clusters/pagani_horologerie/ASSETS.md`), set `pagani_horologerie`: the Pagani Utopia's
//! binnacle from boards v4.0 to v4.5 (`crates/fh6-clusters/src/clusters/pagani_horologerie/RESEARCH.md`;
//! board, photos and masters in `D:\FH6\dashes\pagani_horologerie\`).
//!
//! - **Milling macro (ComfyUI, SDXL):** the uneven grain of a blasted aluminium face, seamless and
//!   grey. It is no picture of the metal: it moves the ribs between the machined lines up and
//!   down by a fraction of a px, drawn out along them, so the light runs unevenly as on a real cut.
//! - **Binnacle plate (Blender, Cycles, the hero library):** the cockpit view's static hardware at
//!   1:1 over the whole envelope, one assembly with real heights ([`shape`]): the milled light
//!   aluminium body with its rolled edge and lobes, the openings' polished lips, the carbon brow, the
//!   crossbar, the buttons and screws, and the two dials with their collars, printed rings, silver
//!   centres and bolted portholes. Turned faces carry the lathe's marks as geometry, so their fan of
//!   light turns with the key. Rendered at the rest key and the two G-swing keys; the cluster blends
//!   them with lateral G.
//! - **Sprites (the same studio, square frames, pivot at the centre):** the needle lit from eight
//!   sides (the cluster turns it and blends the two renders nearest to the light), its hub, the
//!   porthole's wheel (lit evenly all round, so it can turn) and the domed cap on its axis.
//!
//! The film-grade method (`film-grade-hardware`): real metal colours in a studio of lamps that end, at
//! -3 stops, so the metal is as dark as in TJX's film render and only its edges gleam. The camera is
//! parallel, so the shape bends each face a little ([`shape::EYE`], the body's shoulder) and the light
//! travels over it. The 16-bit master is kept [`HEADROOM`] stops darker, so that no mirrored lamp clips in
//! it; [`Grade`] gives exactly those stops back and rolls the glints off under 0.35.
//!
//! Not here: the marks and numerals, the screen's content and the warning lights (the kit draws
//! them), and the hood view (cockpit only).
//!
//! `cargo run --release -p asset-forge -- --masters pagani_horologerie build --set pagani_horologerie`
//! (local card, under the local GPU lock). `--only look` renders the same scenes with few samples into
//! the scratch folder instead and leaves the repo alone. The cluster draws its procedural hardware when
//! the files are missing.
mod shape;

use crate::ctx::Ctx;
use crate::error::{io_err, Result};
use crate::hero::frame::{self, Frame};
use crate::hero::mat::{self, metal, Mat};
use crate::hero::part::Part;
use crate::hero::rig::{Light, Rig, SWING};
use crate::hero::texture::{self, Recipe};
use crate::hero::{Passes, Rendered, Scene};
use crate::img::{self, Img};
use shape::{Cut, Finish};
use std::fmt::Write as _;
use std::path::{Path, PathBuf};

/// The milling macro. SDXL draws the organic part, the metal's uneven grain; the lines themselves are
/// modelled, because SDXL cannot hold an exact pitch. The prompt and the seed are the best of six in
/// the look tests of 2026-12-22 (prompts that name milling drew dents, stains and folded sheets).
const MILLING: Recipe = Recipe {
    name: "pagani_horologerie_milling",
    prompt: "close-up texture of sandblasted aluminium, fine irregular metal grain, matte, seamless \
             tileable texture, flat orthographic material scan, uniform all over, even diffuse light, \
             neutral grey, high detail",
    negative: "frame, border, box, object, sheet, fold, crease, bend, edge, corner, hole, screw, diamond \
               plate, tread plate, embossed pattern, grid, tiles, large dents, large scratches, rust, \
               stain, text, logo, perspective, shadow, strong reflection, highlight, gradient, \
               vignette, blurry, cartoon, colour tint, fabric, leather, carbon",
    seed: 40_221,
};
/// The macro's size, and how many of its px make one texel of the relief.
const MILL_SIZE: usize = 4096;
const MILL_STEP: usize = 8;
/// The radius (px of the macro) over which its own light is evened out.
const MILL_LEVEL: usize = 96;
/// One repeat of the macro covers this many local px.
const MILL_TILE: f32 = 1024.0;
/// The window (relief texels) over which the macro's brightness and contrast are evened out, and one
/// standard deviation of the result round mid grey.
const MILL_WINDOW: usize = 6;
const MILL_SPREAD: f32 = 0.1;
/// How far one deviation of a texel moves the metal (px).
const MILL_DEPTH: f32 = 0.05;

/// Output folder (repo-relative).
const DIR: &str = "assets/clusters/pagani_horologerie";
/// Cycles samples of a sprite, and of the plate, whose thin lips need more: the light on them is a line
/// about a pixel wide.
const SAMPLES: u32 = 256;
const PLATE_SAMPLES: u32 = 1536;
/// The screen's without the housing: plain rolled metal, no fine relief.
const ALONE_SAMPLES: u32 = 768;
/// Render px per runtime px of the masters.
const MASTER: usize = 2;
/// The picture's exposure (stops). The metal keeps its real colour and the exposure makes it dark, as in TJX's
/// film.
const STOPS: f32 = -3.0;
/// How many stops darker the master is kept, so that the lamps mirrored in the rims do not clip in its 16 bits.
const HEADROOM: f32 = 3.0;
/// The studio is built for the whole binnacle, so a sprite meets the light it meets on the plate.
const SPAN: f32 = 1440.0;

/// From the master to the dash: its headroom back, then a knee that rolls the highlights off under a cap it
/// never reaches. The hue is kept, but for the green of [`no_green`].
#[derive(Debug, Clone, Copy, PartialEq)]
struct Grade {
    /// Stops over the plate's exposure.
    lift: f32,
    knee: f32,
    cap: f32,
}

/// The plate's (film bar, 2026-12-22): the body stays as it was lit, and the glints roll off under 0.35.
const GRADE: Grade = Grade {
    lift: 0.0,
    knee: 0.08,
    cap: 0.35,
};
/// The open rev dial has no brow to shade the turned centre. Its brightest key
/// reaches 0.247 at p95 with the plate grade. Keep the same knee and darks.
const OPEN_REV: Grade = Grade { cap: 0.24, ..GRADE };
/// The grade of the hand and of the wheel's bearing. They are so thin that they are nearly all edge, so the
/// plate's glints would light up half of them: their 95th percentile has to stay under 0.20 as well.
const THIN: Grade = Grade {
    lift: 0.0,
    knee: 0.05,
    cap: 0.24,
};
/// The grade of the porthole's wheel. It turns, so it is lit evenly all round and not by the studio, and its
/// exposure is set here: its rim and spokes are lighter than the plate they lie under (C2, C3).
const WHEEL: Grade = Grade { lift: 1.4, ..GRADE };

/// Linear light without the room picture's green. No lamp of the studio is green, but that picture has a
/// green corner, and where a rim mirrors nothing else, it showed as a teal line. In a cool reflection green
/// goes down to half-way between red and blue, in a warm one to the red. The luminance stays.
fn no_green(lin: [f32; 3]) -> [f32; 3] {
    let [r, g, b] = lin;
    let most = if b > r { 0.5 * (r + b) } else { r };
    if g <= most {
        return lin;
    }
    let out = [r, most, b];
    let k = luminance(lin) / luminance(out).max(1e-6);
    out.map(|v| v * k)
}

/// Relative luminance of linear light.
fn luminance([r, g, b]: [f32; 3]) -> f32 {
    0.2126 * r + 0.7152 * g + 0.0722 * b
}

impl Grade {
    /// Grades a straight-alpha, sRGB-encoded image in linear light.
    fn apply(self, im: &mut Img) {
        let c = im.c;
        let (gain, span) = ((HEADROOM + self.lift).exp2(), self.cap - self.knee);
        for px in im.data.chunks_exact_mut(c.max(3)) {
            let lin = no_green([0, 1, 2].map(|i| img::srgb_decode(px[i]) * gain));
            let y = luminance(lin);
            let k = if y > self.knee {
                let u = (y - self.knee) / span;
                (self.knee + span * u / (1.0 + u)) / y
            } else {
                1.0
            };
            for (v, l) in px.iter_mut().zip(lin) {
                *v = img::srgb_encode(l * k);
            }
        }
    }
}

/// The material of a finish: real colours, which the exposure and the grade bring to the dash. The
/// lathe's marks and the carbon's weave are in the mesh, so the silver, its hub and the buttons need no
/// grain: the car's are smooth, with nothing but their fan of light (A8, A9, G1).
fn material(f: Finish) -> Mat {
    const ALU: [f32; 3] = [0.84, 0.88, 0.95];
    const SILVER: [f32; 3] = [0.88, 0.89, 0.91];
    const NICKEL: [f32; 3] = [0.63, 0.645, 0.67];
    match f {
        Finish::Milled => mat::polished(ALU).rough(0.32),
        Finish::Groove => mat::polished(ALU.map(|c| c * 0.30)).rough(0.45),
        Finish::Polished => mat::polished(metal::ALUMINIUM).rough(0.19),
        Finish::Lip => mat::polished(metal::ALUMINIUM).rough(0.24),
        Finish::Rod => mat::polished(metal::ALUMINIUM).rough(0.16),
        Finish::Ledge => mat::polished([0.16, 0.165, 0.18]).rough(0.40),
        Finish::Wall => mat::matte([0.012, 0.012, 0.014]),
        // No shading at all: a black with a coat mirrors the studio and reads grey.
        Finish::Black => mat::emissive([0.0, 0.0, 0.0], 0.0),
        Finish::Glass => mat::ink([0.004, 0.004, 0.005]).rough(0.18).set("spec", 0.25),
        Finish::Print => mat::polished([0.090, 0.091, 0.097]).rough(0.36),
        Finish::Ticks => mat::polished([0.110, 0.111, 0.118]).rough(0.34),
        Finish::Bevel => mat::polished([0.10, 0.10, 0.11]).rough(0.36),
        Finish::Collar => mat::polished([0.60, 0.61, 0.64]).rough(0.22),
        Finish::Silver => mat::polished(SILVER).rough(0.28),
        Finish::Almond => mat::brushed(SILVER).rough(0.26).set("aniso", 0.0),
        Finish::Steel => mat::polished([0.82, 0.86, 0.94]).rough(0.30),
        Finish::Rolled => mat::polished(NICKEL).rough(0.30),
        Finish::Blasted => mat::machined_alu()
            .color([0.40, 0.405, 0.425])
            .rough(0.36)
            .set("grain", 0.6),
        Finish::Train => mat::spun([0.42, 0.43, 0.45]).rough(0.27).set("across", true),
        Finish::Gilt => mat::polished([0.72, 0.50, 0.18]).rough(0.24),
        // A clearer coat mirrors the lamps' own edges, and the brow's round ends look creased.
        Finish::Carbon => mat::polished([0.10, 0.101, 0.107])
            .rough(0.30)
            .set("coat", 1.0)
            .set("coat_rough", 0.22),
        Finish::Lacquer => mat::ink([0.006, 0.006, 0.007])
            .rough(0.34)
            .set("coat", 1.0)
            .set("coat_rough", 0.09),
        Finish::Ink => mat::matte([0.010, 0.010, 0.012]).set("spec", 0.2),
        Finish::Blade => mat::polished([0.90, 0.91, 0.95]).rough(0.30),
        Finish::Lume => mat::ink([0.82, 0.83, 0.86]),
    }
    .named(&format!("pagani_{f:?}"))
}

/// A piece in its materials. (Slot 1 stays empty: Blender turns that slot's faces, see
/// [`crate::hero::sculpt`].)
fn part(c: Cut) -> Part {
    let [main, wall, second] = c.of.map(material);
    Part::mesh(&c.name, c.at, 0.0, c.mesh, vec![main, wall.clone(), wall, second])
}

/// The studio, aimed at `at`: dark, with lights that have a shape and an end, so that each face the driver's eye
/// sees under a changing angle ([`shape::EYE`]) runs through one of them and out again.
fn studio(at: [f32; 2]) -> Rig {
    const FAR: f32 = SPAN * 2.2;
    let key = SWING[0];
    let mut lights = vec![
        // The hard key: chamfers, ridges, the hand's facets, and the shadows.
        Light::soft("key", key, 36.0, FAR, 288.0, 1.9).tint([1.0, 0.97, 0.92]),
        // One box overhead, a little to the left: the pool of light on the body and the silver.
        Light::soft("sky", key - 25.0, 80.0, SPAN * 2.0, 1000.0, 0.14),
        // A cool one on the other side, for the right half of the face.
        Light::soft("sky2", 10.0, 74.0, SPAN * 2.0, 700.0, 0.05).tint([0.9, 0.95, 1.0]),
        // Three thin strips that draw the gleam on every edge: opposite the key, low beside it, and from the
        // driver's left knee for the lower edges. From straight below it lit both ends of the body alike.
        Light::strip("rim", key + 180.0, 14.0, SPAN * 1.8, SPAN * 1.4, SPAN * 0.08, 0.8).tint([0.85, 0.93, 1.0]),
        Light::strip("low", key, 8.0, SPAN * 1.8, SPAN * 1.4, SPAN * 0.08, 0.8),
        Light::strip("south", 118.0, 36.0, SPAN * 1.8, SPAN * 1.6, SPAN * 0.10, 0.45).tint([1.0, 0.97, 0.93]),
        // A box over the driver's lap and one on the right: the gleam that slides over the body's lower left
        // edge and over the right dial's outer shoulder.
        Light::soft("lap", 125.0, 58.0, SPAN * 2.0, 700.0, 0.10).tint([1.0, 0.97, 0.93]),
        Light::soft("right", 0.0, 50.0, SPAN * 2.0, 900.0, 0.16).tint([0.95, 0.97, 1.0]),
    ];
    // The surround: just enough that no slope is a hole.
    for (name, az) in [("cyc_n", -90.0), ("cyc_e", 0.0), ("cyc_s", 90.0), ("cyc_w", 180.0)] {
        lights.push(Light::soft(name, az, 30.0, FAR, SPAN * 1.3, 0.10));
    }
    Rig {
        lights,
        hdri: 0.05,
        hdri_rot: key,
        target: [at[0], at[1], 0.0],
        exposure: STOPS - HEADROOM,
        env: None,
    }
}

/// Twelve equal soft lights all round at 50 degrees up and no key: a part lit with no direction, so
/// the cluster can turn its sprite without its highlight turning too.
fn ring_rig() -> Rig {
    const NAMES: [&str; 12] = [
        "ring00", "ring01", "ring02", "ring03", "ring04", "ring05", "ring06", "ring07", "ring08", "ring09", "ring10",
        "ring11",
    ];
    Rig {
        lights: (0u8..)
            .zip(NAMES)
            .map(|(k, n)| Light::soft(n, 30.0 * f32::from(k), 50.0, SPAN * 2.2, SPAN * 0.5, 0.22))
            .collect(),
        hdri: 0.05,
        hdri_rot: 0.0,
        target: [0.0, 0.0, 0.0],
        exposure: STOPS - HEADROOM,
        env: None,
    }
}

/// A scene of `cuts` in the studio.
fn scene(name: &str, frame: Frame, cuts: Vec<Cut>) -> Scene {
    let mut sc = Scene::new(&format!("pagani_{name}"), frame);
    let env = Frame::envelope(&frame::COCKPIT).centre();
    sc.rig = studio(env);
    sc.samples = SAMPLES;
    sc.passes = Passes {
        beauty: true,
        swing: true,
        data: false,
        ao: false,
        rmh: false,
        emission: false,
    };
    for c in cuts {
        sc.add(part(c));
    }
    sc
}

/// How a sprite is lit.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Lit {
    /// Like the plate: the rest key and the two swing keys.
    Still,
    /// Once from each of eight sides, 45 degrees apart, for a hand the cluster turns.
    Hand,
    /// Evenly all round, for a wheel the cluster turns.
    Wheel,
}

/// The needle's keys: the light's azimuth in each of its renders (degrees clockwise from 3 o'clock).
const HAND_KEYS: [f32; 8] = [-135.0, -90.0, -45.0, 0.0, 45.0, 90.0, 135.0, 180.0];

/// One sprite: a square frame of `size` px round the pivot.
struct Sprite {
    file: &'static str,
    size: f32,
    lit: Lit,
    grade: Grade,
    what: &'static str,
    cuts: Vec<Cut>,
}

/// The sprites the cluster places over the plate.
fn sprites() -> Vec<Sprite> {
    vec![
        Sprite {
            file: "needle",
            size: 2.0 * (shape::NEEDLE_TIP + 8.0),
            lit: Lit::Hand,
            grade: THIN,
            what: "the needle: two bars with a slot between them, a slim neck, a white baton and a looped counterweight (photos A3, A8, G1); one render per 45 degrees of light, the cluster turns it and blends the two nearest",
            cuts: shape::needle(),
        },
        Sprite {
            file: "hub",
            size: 2.0 * (shape::HUB + 3.0),
            lit: Lit::Still,
            grade: GRADE,
            what: "the needle's hub: a turned steel cap with a rolled edge (A8), drawn unturned over the needle",
            cuts: shape::hub(),
        },
        Sprite {
            file: "crown_wheel",
            size: 2.0 * (shape::WHEEL_R + 3.0),
            lit: Lit::Wheel,
            grade: WHEEL,
            what: "the porthole's wheel: thirty teeth, four flared spokes (C2, D1), lit evenly all round so it can turn",
            cuts: shape::wheel(),
        },
        Sprite {
            file: "port_bearing",
            size: 2.0 * (shape::BEARING_R + 3.0),
            lit: Lit::Still,
            grade: THIN,
            what: "the wheel's bearing: a turned collar and one polished domed cap on the wheel's own axis (C2, C3, D1)",
            cuts: shape::bearing(),
        },
    ]
}

/// One render of the set: its scene, the runtime files' stem, the ledger's words, the render px per
/// runtime px and the grade.
struct Job {
    file: &'static str,
    what: &'static str,
    down: usize,
    grade: Grade,
    scene: Scene,
}

/// The plate, the sprites, then the screen and the two dials without the housing.
fn jobs(relief: &dyn Fn(f32, f32) -> f32) -> Vec<Job> {
    let frame = Frame::envelope(&frame::COCKPIT).scaled(MASTER as f32);
    let mut plate = scene("plate_cockpit", frame, shape::binnacle(relief));
    plate.samples = PLATE_SAMPLES;
    let mut jobs = vec![Job {
        file: "plate_cockpit",
        what: "the cockpit binnacle: milled light aluminium with its rolled edge, the screen's and the windows' polished lips, the carbon brow with its dropped ends, crossbar, buttons, screws, LIFTER and SOFT, and two dials (slim polished lip between satin slopes, satin-black printed ring, turned silver centre with its almond plate, bolted porthole)",
        down: MASTER,
        grade: GRADE,
        scene: plate,
    }];
    jobs.extend(sprites().into_iter().map(|sp| Job {
        file: sp.file,
        what: sp.what,
        down: sp.down(),
        grade: sp.grade,
        scene: sp.scene(),
    }));
    let side = shape::DIAL_ALONE;
    let [[lx, ly], [rx, ry]] = [-1.0, 1.0].map(shape::dial_alone_at);
    let alone = [
        (
            "screen_alone",
            "the screen without the housing (the OSD's housing row off): its lip, its crossbar and a rolled edge of its own, black inside",
            shape::SCREEN_ALONE,
            shape::screen_alone(),
        ),
        (
            "dial_rev_alone",
            "the rev counter without the housing: the plate's own dial with nothing round it that its collar could mirror",
            [lx, ly, side, side],
            shape::dial_alone(-1.0),
        ),
        (
            "dial_speed_alone",
            "the speedometer without the housing, the same way",
            [rx, ry, side, side],
            shape::dial_alone(1.0),
        ),
    ];
    jobs.extend(alone.into_iter().map(|(file, what, [x, y, w, h], cuts)| {
        let mut scene = scene(file, Frame::rect(x, y, w, h).scaled(MASTER as f32), cuts);
        scene.samples = ALONE_SAMPLES;
        Job {
            file,
            what,
            down: MASTER,
            grade: if file == "dial_rev_alone" { OPEN_REV } else { GRADE },
            scene,
        }
    }));
    jobs
}

impl Sprite {
    /// Its scene, in the plate's studio round the pivot.
    fn scene(self) -> Scene {
        let frame = Frame::square(0.0, 0.0, self.size).scaled(MASTER as f32);
        let mut sc = scene(self.file, frame, self.cuts);
        sc.rig = studio([0.0, 0.0]);
        match self.lit {
            Lit::Still => {}
            Lit::Hand => sc.swing = HAND_KEYS[1..].to_vec(),
            Lit::Wheel => {
                sc.rig = ring_rig();
                sc.passes = Passes::BEAUTY;
            }
        }
        sc
    }

    /// Render px per runtime px: a turning sprite keeps the master's 2x, so it stays sharp at every
    /// angle.
    fn down(&self) -> usize {
        if self.lit == Lit::Still {
            MASTER
        } else {
            1
        }
    }
}

/// The macro with its light evened out. SDXL drew its picture a little brighter at the top than at the
/// foot, and where the two edges met, that stayed as a faint line through the tile's middle. The grain
/// keeps its contrast and its colour.
fn level(tile: &Img) -> Img {
    let (w, h) = (tile.w, tile.h);
    let lum: Vec<f32> = (0..w * h)
        .map(|i| {
            img::luma(
                tile.get(i % w, i / w, 0),
                tile.get(i % w, i / w, 1),
                tile.get(i % w, i / w, 2),
            )
        })
        .collect();
    let mean = lum.iter().map(|&v| f64::from(v)).sum::<f64>() / lum.len().max(1) as f64;
    let soft = img::box_blur_wrap(&lum, w, h, MILL_LEVEL);
    let soft = img::box_blur_wrap(&soft, w, h, MILL_LEVEL);
    Img::from_fn(w, h, 3, |x, y| {
        let k = mean as f32 / soft[y * w + x].max(1e-3);
        let [r, g, b] = [0, 1, 2].map(|c| img::srgb_encode((img::srgb_decode(tile.get(x, y, c)) * k).min(1.0)));
        [r, g, b, 1.0]
    })
}

/// The milling macro as relief: the metal's own height (px) at a point of the machined face.
struct Relief {
    texels: Img,
}

impl Relief {
    /// Reads the macro at `path`, scaled to one texel per 2 px and made neutral.
    fn load(path: &Path) -> Result<Self> {
        let small = img::box_down(&img::load(path)?, MILL_STEP);
        Ok(Self {
            texels: img::neutral_luma(&small, MILL_WINDOW, MILL_SPREAD),
        })
    }

    /// The height at a point, on a smooth curve through the texels round it. Straight steps from texel to
    /// texel would turn the light in flat tiles, and a machined rib has none.
    fn at(&self, x: f32, y: f32) -> f32 {
        let k = self.texels.w as f32 / MILL_TILE;
        let [(x0, across), (y0, along)] = [x, y].map(|v| spline(v * k - 0.5));
        let mut mean = 0.0;
        for (j, b) in (0_isize..).zip(along) {
            for (i, a) in (0_isize..).zip(across) {
                mean += a * b * self.texels.get_wrap(x0 + i, y0 + j, 0);
            }
        }
        (mean - 0.5) / MILL_SPREAD * MILL_DEPTH
    }
}

/// The first of the four texels round `v` (texels), and the weight of each on a cubic B-spline.
fn spline(v: f32) -> (isize, [f32; 4]) {
    let t = v - v.floor();
    let u = 1.0 - t;
    let near = |t: f32| 3.0 * t.powi(3) - 6.0 * t * t + 4.0;
    (
        v.floor() as isize - 1,
        [u.powi(3), near(t), near(u), t.powi(3)].map(|w| w / 6.0),
    )
}

/// Key `path` of the render `job`, graded and at its runtime size.
fn graded(path: &Path, job: &Job) -> Result<Img> {
    let mut im = img::load(path)?.to_channels(4);
    job.grade.apply(&mut im);
    Ok(img::box_down(&im, job.down))
}

/// Writes a render's keys to the repo as `<file>_k<i>.png`, with a ledger row each.
fn keep(ctx: &Ctx, job: &Job, out: &Rendered, rows: &mut Vec<String>) -> Result<()> {
    let Job {
        file,
        what,
        grade,
        scene: sc,
        ..
    } = job;
    let keys = sc.rigs();
    for (i, path) in out.beauty.iter().enumerate() {
        let im = graded(path, job)?;
        let name = format!("{file}_k{i}.png");
        let bytes = img::save_png(&im, &ctx.abs(&format!("{DIR}/{name}")), false, true)?;
        let key = match keys.get(i).and_then(|r| r.lights.first()) {
            Some(l) if l.name == "key" => format!("key azimuth {:.0} degrees", l.az),
            _ => "lit evenly all round".into(),
        };
        rows.push(format!(
            "| `{name}` | colour, straight alpha | {}x{} | {} KB | blender:hero (Cycles, {} samples, seed 0, {STOPS} stops, 16-bit {MASTER}x master `D:\\FH6\\dashes\\pagani_horologerie\\masters\\hero_{}\\beauty_{i}.png` kept {HEADROOM} stops darker; {}knee {} under {}); {key} | MIT (asset-forge) | {what} |",
            im.w,
            im.h,
            bytes / 1024,
            sc.samples,
            sc.name,
            if grade.lift > 0.0 {
                format!("lifted {} stops; ", grade.lift)
            } else {
                String::new()
            },
            grade.knee,
            grade.cap,
        ));
    }
    Ok(())
}

/// The look test: the same scenes with few samples, graded, into `<scratch>\look\` and the masters'
/// `look\`.
fn look(ctx: &Ctx, scratch: &Path, relief: &dyn Fn(f32, f32) -> f32) -> Result<()> {
    let to = scratch.join("look");
    for mut job in jobs(relief) {
        job.scene.samples = 64;
        println!("  look {} ({} parts)", job.file, job.scene.parts.len());
        let out = job.scene.render(&ctx.paths, &to.join(job.file))?;
        for (i, path) in out.beauty.iter().enumerate() {
            let to = to.join(format!("{}_k{i}.png", job.file));
            img::save_png(&graded(path, &job)?, &to, false, true)?;
            if let Some(m) = &ctx.paths.masters {
                copy_master(m, "look", &to)?;
            }
        }
    }
    println!("  look test in {}", to.display());
    Ok(())
}

/// Writes the scenes and draws nothing: `hero-scene` tries lights and materials on them.
fn scenes(scratch: &Path, relief: &dyn Fn(f32, f32) -> f32) -> Result<()> {
    let to = scratch.join("scenes");
    std::fs::create_dir_all(&to).map_err(|e| io_err(&to, e))?;
    for job in jobs(relief) {
        let text = job.scene.to_json(&to.join(job.file)).to_string();
        img::write_file(&to.join(format!("{}.json", job.file)), text.as_bytes())?;
    }
    println!("  scenes in {}", to.display());
    Ok(())
}

/// Builds the plate and the sprites, and writes the dash's ledger.
pub fn build(ctx: &mut Ctx) -> Result<()> {
    let scratch = ctx.scratch("pagani_horologerie")?;
    let looking = ctx.only.as_deref().is_some_and(|o| o.starts_with("look"));
    // 1. ComfyUI: the milling macro.
    let textures = scratch.join("textures");
    let macro_png = texture::make_texture(&ctx.paths, &MILLING, MILL_SIZE, &textures).and_then(|tile| {
        let to = textures.join("level").join(file_name(&tile));
        img::save_png(&level(&img::load(&tile)?), &to, false, true)?;
        Ok(to)
    });
    if let (Some(m), Ok(tile)) = (&ctx.paths.masters, &macro_png) {
        // Asset check lays the tile beside the picture SDXL drew (A12).
        copy_master(m, "comfyui", tile)?;
        copy_master(m, "comfyui", &textures.join(format!("{}_base.png", MILLING.name)))?;
    }
    let relief = match macro_png.as_deref().map(Relief::load) {
        Ok(r) => Some(r?),
        Err(e) if looking => {
            println!("  no milling macro for the look tests: {e}");
            None
        }
        Err(_) => None,
    };
    let height = |x: f32, y: f32| relief.as_ref().map_or(0.0, |r| r.at(x, y));
    if ctx.only.as_deref() == Some("scenes") {
        return scenes(&scratch, &height);
    }
    if looking {
        return look(ctx, &scratch, &height);
    }
    let macro_png = macro_png?;
    let out_dir = ctx.abs(DIR);
    std::fs::create_dir_all(&out_dir).map_err(|e| io_err(&out_dir, e))?;
    let mut rows = vec![format!(
        "| (no runtime file: cut into the plate's face) | seamless milling macro | {MILL_SIZE}x{MILL_SIZE} | master | comfyui:pagani_horologerie::MILLING (SDXL base 1.0 + refiner when installed, 1024², dpmpp_2m karras, half-offset seam repaint at denoise 0.55, 4x-UltraSharp, its light evened out over {MILL_LEVEL} px) seed={seed} prompt=\"{prompt}\" | CreativeML Open RAIL++-M output (SDXL); MIT (asset-forge) | the machined face's grain: it moves the ribs by {MILL_DEPTH} px per deviation, drawn out along the lines like a cutter's streaks; one repeat per {MILL_TILE} px. Master `D:\\FH6\\dashes\\pagani_horologerie\\masters\\comfyui\\{file}` |",
        seed = MILLING.seed,
        prompt = MILLING.prompt.split_whitespace().collect::<Vec<_>>().join(" "),
        file = file_name(&macro_png),
    )];
    // 2. Blender: the plate, then the sprites. `--only plate` renders that one part and keeps it in the
    // scratch folder, where the next full build finds it: two short turns on the card for one long one.
    let only = ctx.only.clone();
    for job in jobs(&height) {
        if only.as_deref().is_some_and(|o| !job.file.starts_with(o)) {
            continue;
        }
        println!("  blender {} ({} parts)", job.file, job.scene.parts.len());
        let out = job.scene.render(&ctx.paths, &scratch.join(job.file))?;
        if only.is_none() {
            keep(ctx, &job, &out, &mut rows)?;
        }
    }
    if only.is_some() {
        return Ok(());
    }
    let mut md = String::from(
        "# PaganiHorologerie assets\n\nBuilt by `cargo run --release -p asset-forge -- --masters pagani_horologerie build --set pagani_horologerie` (recipe `tools/asset-forge/src/recipes/pagani_horologerie.rs`, from boards v4.0 to v4.5). The plate covers the cockpit envelope at 1:1 (1440x560 from (-720, -320), local 4K px); each sprite is a square frame with the pivot at its centre, the turning ones at 2x. The plate's, the hub's and the bearing's `_k0` is the rest key and `_k1` and `_k2` are the G-swing keys; the needle's `_k0` to `_k7` are the light from eight sides, 45 degrees apart from -135. The cluster draws its procedural hardware when the files are missing.\n\n| File | Kind | Size | Bytes | Generator (recipe + seed) | Licence | Used for |\n|---|---|---|---|---|---|---|\n",
    );
    for r in rows {
        let _ = writeln!(md, "{r}");
    }
    img::write_file(&ctx.abs(&format!("{DIR}/ASSETS.md")), md.as_bytes())?;
    println!("  wrote {DIR}/ (plate, sprites, ASSETS.md)");
    Ok(())
}

/// Copies `path` into `<masters>/<sub>/`.
fn copy_master(masters: &Path, sub: &str, path: &Path) -> Result<()> {
    let dest = masters.join(sub);
    std::fs::create_dir_all(&dest).map_err(|e| io_err(&dest, e))?;
    let to: PathBuf = dest.join(file_name(path));
    std::fs::copy(path, &to).map_err(|e| io_err(&to, e))?;
    Ok(())
}

/// The file name of `path` (empty when it has none).
fn file_name(path: &Path) -> String {
    path.file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn plate() -> Scene {
        let frame = Frame::envelope(&frame::COCKPIT);
        scene("plate_cockpit", frame, shape::binnacle(&|_, _| 0.0))
    }

    /// Every finish has its own material: a scene keeps one material per name.
    #[test]
    fn the_scenes_are_complete_and_their_materials_are_told_apart() {
        let sc = plate();
        assert_eq!(sc.frame.resolution(), (1440, 560));
        assert_eq!(sc.rigs().len(), 3);
        for m in sc.materials() {
            for p in &sc.parts {
                assert!(p.mats.iter().all(|o| o.name() != m.name() || *o == m), "{}", m.name());
            }
        }
        let names: Vec<&str> = sprites().iter().map(|s| s.file).collect();
        assert_eq!(names, ["needle", "hub", "crown_wheel", "port_bearing"]);
        for (sp, keys) in sprites().into_iter().zip([8, 3, 1, 3]) {
            let (size, file, down) = (sp.size, sp.file, sp.down());
            let half = size * 0.5 - 1.0;
            for c in &sp.cuts {
                let b = c.bounds();
                assert!(b.iter().all(|v| v.abs() < half), "{file} {}: {b:?}", c.name);
            }
            let sc = sp.scene();
            let n = if sc.passes.swing { 1 + sc.swing.len() } else { 1 };
            assert_eq!(n, keys, "{file}");
            assert_eq!(sc.frame.resolution().0 as usize % down, 0, "{file}");
            assert!(sc.rig.exposure == STOPS - HEADROOM, "{file}");
        }
    }

    /// The needle meets the light from each of its eight sides, 45 degrees apart.
    #[test]
    fn the_hand_is_lit_from_all_round() {
        let Some(sp) = sprites().into_iter().find(|s| s.lit == Lit::Hand) else {
            unreachable!("no needle");
        };
        let az: Vec<f32> = sp.scene().rigs().iter().map(|r| r.lights[0].az).collect();
        assert_eq!(az, HAND_KEYS);
        for w in HAND_KEYS.windows(2) {
            assert_eq!(w[1] - w[0], 45.0);
        }
    }

    #[test]
    fn only_the_open_rev_dial_uses_the_tighter_highlights() {
        let set = jobs(&|_, _| 0.0);
        let grade = |name: &str| set.iter().find(|j| j.file == name).unwrap().grade;
        assert_eq!(grade("dial_rev_alone"), Grade { cap: 0.24, ..GRADE });
        for name in ["plate_cockpit", "screen_alone", "dial_speed_alone"] {
            assert_eq!(grade(name), GRADE, "{name}");
        }
    }

    /// The grade gives the master's headroom back below the knee, and rolls off without a flat top above it.
    #[test]
    fn the_grade_keeps_the_darks_and_rolls_the_highlights_off_under_the_cap() {
        let steps: Vec<f32> = (0..=64).map(|k| k as f32 / 64.0).collect();
        let im = Img::from_fn(steps.len(), 1, 4, |x, _| {
            let v = img::srgb_encode(steps[x]);
            [v, v, v, 0.5]
        });
        for grade in [GRADE, OPEN_REV, THIN, WHEEL] {
            let gain = (HEADROOM + grade.lift).exp2();
            let mut im = im.clone();
            grade.apply(&mut im);
            let out: Vec<f32> = (0..steps.len()).map(|x| img::srgb_decode(im.get(x, 0, 1))).collect();
            for (i, (a, b)) in steps.iter().zip(&out).enumerate() {
                assert!(*b < grade.cap, "{a} gives {b}");
                assert!(i == 0 || *b > out[i - 1], "flat at {a}");
                if a * gain <= grade.knee {
                    assert!((b - a * gain).abs() < 1e-3, "{a} gives {b}");
                }
            }
            assert!((im.get(3, 0, 3) - 0.5).abs() < 1e-6);
        }
    }

    /// The room picture's teal turns into cool steel; every colour the hardware has stays.
    #[test]
    fn the_grade_takes_the_green_out_and_leaves_the_metals_alone() {
        for metal in [[0.2; 3], [0.2, 0.22, 0.26], [0.3, 0.27, 0.22], [0.24, 0.16, 0.05]] {
            assert_eq!(no_green(metal), metal);
        }
        for teal in [[0.022, 0.031, 0.029], [0.02, 0.03, 0.02], [0.03, 0.04, 0.02]] {
            let [r, g, b] = no_green(teal);
            assert!(g <= r.max(b) * 1.0001, "{teal:?} stays green");
            assert!((luminance([r, g, b]) - luminance(teal)).abs() < 1e-5, "{teal:?}");
        }
    }

    /// The macro's own light goes, its grain stays.
    #[test]
    fn the_macro_is_levelled_and_keeps_its_grain() {
        let n = 1024;
        let light = |y: usize| 0.62 - 0.05 * y as f32 / n as f32;
        let grain = |x: usize, y: usize| 0.02 * ((x * 7 + y * 13) % 5) as f32;
        let tile = Img::from_fn(n, 8, 3, |x, y| {
            let v = light(x) + grain(x, y);
            [v, v, v, 1.0]
        });
        let out = level(&tile);
        // Means over blocks of 32 px, clear of the wrap, and the spread inside one block.
        let block = |im: &Img, b: usize| {
            let v: Vec<f32> = (0..32 * 8).map(|i| im.get(b * 32 + i % 32, i / 32, 0)).collect();
            let mean = v.iter().sum::<f32>() / v.len() as f32;
            (mean, v.iter().map(|q| (q - mean).abs()).fold(0.0_f32, f32::max))
        };
        let (before, after) = ([8, 23].map(|b| block(&tile, b)), [8, 23].map(|b| block(&out, b)));
        assert!((before[0].0 - before[1].0).abs() > 0.02, "{before:?}");
        assert!((after[0].0 - after[1].0).abs() < 0.004, "{after:?}");
        for (a, b) in after.iter().zip(&before) {
            assert!(
                (a.1 / b.1 - 1.0).abs() < 0.1,
                "the grain keeps its contrast: {} {}",
                a.1,
                b.1
            );
        }
    }

    /// The light on a rib follows the relief's slope, so the slope must run on from texel to texel: where it
    /// jumps, the rib shows flat tiles.
    #[test]
    fn the_slope_of_the_relief_never_jumps() {
        let texels = Img::from_fn(64, 64, 3, |x, y| {
            let v = 0.3 + 0.1 * ((x * 7 + y * 13) % 5) as f32;
            [v, v, v, 1.0]
        });
        let r = Relief {
            texels: img::neutral_luma(&texels, MILL_WINDOW, MILL_SPREAD),
        };
        // Sixteen steps to a texel, over the whole tile.
        let step = MILL_TILE / 64.0 / 16.0;
        let slopes: Vec<f32> = (0..1024)
            .map(|i| (r.at(20.0, (i + 1) as f32 * step) - r.at(20.0, i as f32 * step)) / step)
            .collect();
        let (low, high) = slopes
            .iter()
            .fold((f32::MAX, f32::MIN), |(a, b), &v| (a.min(v), b.max(v)));
        let jump = slopes.windows(2).map(|w| (w[1] - w[0]).abs()).fold(0.0_f32, f32::max);
        assert!(
            high - low > 0.0 && jump < 0.2 * (high - low),
            "{jump} of {}",
            high - low
        );
    }

    /// The macro is evened out round zero, so it adds grain and no slope.
    #[test]
    fn the_relief_is_even_and_shallow() {
        let texels = Img::from_fn(64, 64, 3, |x, y| {
            let v = 0.3 + 0.004 * x as f32 + 0.1 * ((x * 7 + y * 13) % 5) as f32;
            [v, v, v, 1.0]
        });
        let r = Relief {
            texels: img::neutral_luma(&texels, MILL_WINDOW, MILL_SPREAD),
        };
        let n = 64;
        let all: Vec<f32> = (0..n * n)
            .map(|i| r.at((i % n) as f32 * 16.0, (i / n) as f32 * 16.0))
            .collect();
        let mean = all.iter().sum::<f32>() / all.len() as f32;
        assert!(mean.abs() < 0.02, "{mean}");
        assert!(all.iter().all(|v| v.abs() <= 2.6 * MILL_DEPTH));
        assert!(all.iter().any(|v| v.abs() > 0.5 * MILL_DEPTH));
    }
}
