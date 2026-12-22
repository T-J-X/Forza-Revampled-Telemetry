//! CarplayIsland bespoke assets (`assets/clusters/carplay_island/`, ledger
//! `assets/clusters/carplay_island/ASSETS.md`), set `carplay_island`. The glass is maths in the
//! kit (`fh6_kit::OpticalGlass`, `docs/specs/optics.md`); these assets are what it reflects.
//!
//! Order (ComfyUI first, Blender last):
//! - **Cabin plate (ComfyUI, SDXL):** a 4096 × 2048 seamless panorama of a dark car cabin at
//!   night with a few warm practical lights, with the grain that SDXL drew ([`own_grain`]). It
//!   hangs on the cyclorama of the studio, so the glass shows it only as faint detail between
//!   the lights.
//! - **Studio environment (Blender):** six 4096 px cube faces from the cluster's position,
//!   resampled to one octahedral map: the four soft boxes of board R8.1 (key high on the left,
//!   kick on the right, two weak fills) and the family's horizon ring with its lobe at the key.
//! - **Dial bodies (Blender, [`dial`]):** the turned aluminium seat, its dark nickel lip and the
//!   scale's channel, for the rev dial (with its engraved legend), the speed dial and the compact
//!   layout's dial, each at the virtual light's rest azimuth and its ±25° swing; and the scale's
//!   own light on the channel and in the bevel of the lip, which the dash opens up to the value.
//!   One picture for each dial holds all four ([`body`]): the dash draws it in one fill.
//! - **Plan-view car (Blender, [`car`]):** a generic grand tourer at the same three lights, two
//!   thin strips over its flanks among them, and its brake lamps alone.
//!
//! Every picture that never moves is held to the shared plate gate (`hero::gate`), and a build with
//! a fault ends in an error that names them all.
//!
//! The studio script and the octahedral step are Liquid Glass's (`liquid_glass::STUDIO`, panels as
//! data, with boxes whose ends fade), so the two studios differ only in their lights and their
//! plate; the plate is a panorama of the shared texture step (`hero::texture::make_panorama`). The
//! dash draws a procedural fallback for every file that is missing.
//!
//! `cargo run --release -p asset-forge -- --masters carplay_island build --set carplay_island`
//! (hold the local GPU lock while a render is stale). The masters go to the `--masters` folder
//! (`D:\FH6\dashes\carplay_island\masters\`).
mod car;
mod dial;

use crate::blender;
use crate::ctx::Ctx;
use crate::error::{io_err, tool_err, Result};
use crate::hero::gate::{self, Level};
use crate::hero::texture::{self, Recipe};
use crate::hero::tile::{self, Wrap};
use crate::img::{self, Img};
use crate::ledger::fingerprint;
use crate::procedural::blur;
use crate::recipes::liquid_glass;
use serde_json::json;
use std::fmt::Write as _;
use std::path::{Path, PathBuf};

/// Output folder (repo-relative).
const DIR: &str = "assets/clusters/carplay_island";

/// The cabin plate.
const CABIN: Recipe = Recipe {
    name: "carplay_island_cabin",
    prompt: "360 degree panorama of the inside of a dark luxury car cabin at night, \
             black leather seats and dashboard, black headliner, a few small warm amber practical lights, \
             faint city lights far away through tinted glass, low key, cinematic, photographic, wide \
             equirectangular panorama",
    negative: "people, driver, text, logo, watermark, screen, display, bright window, daylight, sun, \
               frame, border, vignette, cartoon, illustration, blurry, jpeg artifacts, tan, brown, \
               orange, cognac leather, beige, badge, emblem, steering wheel, spokes",
    seed: 18_203,
};
/// Width of the cabin plate in px; it is half as tall.
const PLATE_WIDTH: usize = 4096;
/// Half-width of the band round its seam that the cabin plate takes from the shared panorama
/// step, as a share of the width: all that the step paints again (0.08), under the solid part.
const SEAM_KEPT: f32 = 0.13;
/// Radiance of the plate's white on the cyclorama: a second, fainter reflection inside the first
/// one, which makes the cut edges read as thick glass. Well under the key's.
const PLATE_RADIANCE: f32 = 1.5;
/// Blur of the plate (px of its 4096): a cut edge is a few pixels wide, and the lamps and lines of
/// a sharp cabin would stand in it as specks.
const PLATE_SOFTEN_PX: f32 = 28.0;
/// How much of the plate's colour survives on the cyclorama (asset check A4: a warm cabin must not
/// tint the glass at environment gain 16). The plate is a neutral dark cabin.
const PLATE_KEEP_COLOUR: f32 = 0.12;

/// Cube face size, field of view (wider than 90° so bilinear taps never leave a face), Cycles
/// samples and seed.
const FACE_SIZE: usize = 4096;
const FACE_FOV_DEG: f32 = 94.0;
const STUDIO_SAMPLES: u32 = 256;
const BLENDER_SEED: u64 = 18_301;

/// A soft box of the studio in the kit's environment frame (x right, y down the screen, z at the
/// viewer): the direction of its centre, its long side, its half size in tangent units, how far in
/// from its two ends its light has risen to full (tangent units), and its radiance.
struct SoftBox {
    name: &'static str,
    centre: [f32; 3],
    along: [f32; 3],
    half: [f32; 2],
    ends: f32,
    radiance: f32,
}

/// Board R8.1's studio: the key high on the left, the kick on the right that closes the far rims,
/// and two weak fills. A straight rim mirrors one direction along its whole length, so a highlight
/// can only begin and end where the rim turns: each box fades towards its ends, and the light dies
/// away in the corners instead of being cut off. No box covers another, because the dark border of
/// one would cut a hard edge into its neighbour's light.
const PANELS: [SoftBox; 4] = [
    // From 173 to -73 degrees round the screen (clockwise from 3 o'clock): the left rim, the
    // corner it is brightest in and the top rim.
    SoftBox {
        name: "key",
        centre: [-0.602, -0.718, 0.45],
        along: [0.766, -0.643, 0.0],
        half: [1.38, 0.28],
        ends: 0.7,
        radiance: 2.3,
    },
    // From -62 to 22 degrees: the right rim.
    SoftBox {
        name: "kick",
        centre: [0.893, -0.325, 0.42],
        along: [0.342, 0.940, 0.0],
        half: [0.82, 0.24],
        ends: 0.5,
        radiance: 1.3,
    },
    // From 118 to 172 degrees: the corner at the bottom left.
    SoftBox {
        name: "left",
        centre: [-0.778, 0.545, 0.42],
        along: [0.574, 0.819, 0.0],
        half: [0.46, 0.24],
        ends: 0.36,
        radiance: 0.36,
    },
    // From 26 to 114 degrees: the bottom rim.
    SoftBox {
        name: "low",
        centre: [0.325, 0.893, 0.42],
        along: [0.940, -0.342, 0.0],
        half: [0.88, 0.24],
        ends: 0.6,
        radiance: 0.55,
    },
];
/// Softness of every box's two long edges, in tangent units.
const PANEL_SOFT: f32 = 0.10;

/// The one line of `liquid_glass::STUDIO` this studio changes, and what it becomes: the same soft
/// border on the long edges, and ends that fade over `ends`.
const EVEN_BORDER: &str = "    fade = smooth(0.0, 2.0 * float(p['soft']), edge)\n";
const FADING_ENDS: &str = "    fade = (smooth(0.0, 2.0 * float(p['soft']), np.minimum(V, 1.0 - V) * 2.0 * hy)\n            * smooth(0.0, float(p['ends']), np.minimum(U, 1.0 - U) * 2.0 * hx))\n";

/// Liquid Glass's studio script with boxes whose ends fade.
fn studio_script() -> String {
    liquid_glass::STUDIO.replacen(EVEN_BORDER, FADING_ENDS, 1)
}

/// The horizon ring: a faint outline on the steepest facets, its bright lobe at the key's azimuth
/// and a cooler one at the kick's.
const RING_ELEV_DEG: f32 = 9.0;
const RING_BASE: f32 = 0.36;
const RING_KEY: [f32; 3] = [2.0, 2.0, 2.0];
const RING_FAR: [f32; 3] = [0.79, 0.88, 0.98];
const RING_KEY_AZ_DEG: f32 = -130.0;
const RING_FAR_AZ_DEG: f32 = -10.0;
const RING_POWER: f32 = 6.0;

/// The dial pictures cover 500 × 500 4K pixels round the dial's centre and are rendered at 4 times
/// that; the car's covers 2.30 × 4.90 m, 310 px long, rendered at 8 times.
const DIAL_PX: usize = 500;
const DIAL_SCALE: usize = 4;
const CAR_PX: [usize; 2] = [146, 310];
const CAR_SCALE: usize = 8;
const CAR_VIEW_M: [f32; 2] = [2.308, 4.90];
const DIAL_SEED: u64 = 18_411;
const CAR_SEED: u64 = 18_401;
/// 16 to 64 render pixels make one of the picture's, and each takes this many samples.
const PART_SAMPLES: u32 = 192;
/// The virtual light's swing, rest first: degrees for the dials, metres of the key for the car,
/// whose light rests right of the centre line. A wider swing would flatten the car on one side
/// and lose it on the other.
const DIAL_SWINGS_DEG: [f32; 3] = [0.0, -25.0, 25.0];
const CAR_SWINGS_M: [f32; 3] = [0.0, -0.35, 0.35];
/// The legend engraved on the rev dial's seat, in the dash's face.
const LEGEND: &str = "RPM \u{d7} 1000";
const LEGEND_FONT: &str = "assets/fonts/inter-tight/InterTight[wght].ttf";

/// The three dial bodies: name, the crests of the channel's outer and inner wall (4K px), whether
/// the legend is engraved, whether this run also renders the scale's light; a dial without its own
/// takes the one before it. Both dials of the full layout share one light, so it comes from the
/// one without the legend, which would catch it.
const DIALS: [(&str, f32, f32, bool, bool); 3] = [
    ("speed", 207.9, 127.9, false, true),
    ("rev", 207.9, 127.9, true, false),
    ("compact", 193.0, 139.0, false, true),
];

/// Exposure and roll-off of the parts that never move, on linear luminance: under `knee` the
/// render as it is, above it an exponential shoulder that never passes `top`.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Tone {
    gain: f32,
    knee: f32,
    top: f32,
}
const METAL_TONE: Tone = Tone {
    gain: 0.95,
    knee: 0.12,
    top: 0.35,
};
/// How far a master is softened before it is reduced, in pixels of the small picture.
const SOFTEN_PX: f32 = 0.4;
/// The car's roll-off. Its gain follows from [`CAR_P95`] in [`car_curve`].
const CAR_TONE: Tone = Tone {
    gain: 1.0,
    knee: 0.0,
    top: 0.35,
};
/// The car's grade: its mid tones come up by `amount` round luminance `at`, over `width` in the
/// logarithm. The lit half of roof and bonnet stands there; the dark side and the thin strips stay
/// where they are. More would bring the roof to one even grey.
const CAR_LIFT: Lift = Lift {
    amount: 0.40,
    at: 0.08,
    width: 0.5,
};
#[derive(Debug, Clone, Copy, PartialEq)]
struct Lift {
    amount: f32,
    at: f32,
    width: f32,
}
/// Where 95 % of the car's lit pixels end under every light key: a little under [`STATIC_P95`].
const CAR_P95: f32 = 0.192;
/// The brake lamps' picture, and how much brighter red must be than green wherever it gives light:
/// a white lamp or a veil of the room would tint the whole car whenever the driver brakes.
const BRAKE: &str = "car_brake.png";
const BRAKE_RED: f32 = 8.0;
/// The rule for static parts (WOLED burn-in, 0.20): 95 % of a part's lit pixels at most this
/// bright. It is the dashes' own Dark level (`common::face_light::STILL_DARK`), so the metal and
/// the car are the same in every Face light.
const STATIC_P95: f32 = 0.195;
/// White of a light picture, as a multiple of the lit floor's median: the walls and the caustics
/// have room above it.
const LIGHT_WHITE: f32 = 1.10;
/// The roll-off of a light picture round that median, which it leaves where it is: the crests of
/// the caustics come to rest under white and keep their shape, where a cut would make them flat.
const LIGHT_TONE: Tone = Tone {
    gain: 1.079,
    knee: 0.85,
    top: LIGHT_WHITE,
};

/// Cube faces in Blender's frame (x right, y up the screen, z at the viewer): name, forward, up.
const FACES: [(&str, [f32; 3], [f32; 3]); 6] = [
    ("px", [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]),
    ("nx", [-1.0, 0.0, 0.0], [0.0, 1.0, 0.0]),
    ("py", [0.0, 1.0, 0.0], [0.0, 0.0, -1.0]),
    ("ny", [0.0, -1.0, 0.0], [0.0, 0.0, 1.0]),
    ("pz", [0.0, 0.0, 1.0], [0.0, 1.0, 0.0]),
    ("nz", [0.0, 0.0, -1.0], [0.0, 1.0, 0.0]),
];

/// Builds the set: the cabin plate, the Blender studio and the octahedral map.
pub fn build(ctx: &mut Ctx) -> Result<()> {
    let out_dir = ctx.abs(DIR);
    std::fs::create_dir_all(&out_dir).map_err(|e| io_err(&out_dir, e))?;
    let scratch = ctx.scratch("carplay_island")?;
    let masters = ctx.paths.masters.clone();
    let mut master_rows = Vec::new();

    // 1. ComfyUI: the cabin plate.
    let drawn = texture::make_panorama(&ctx.paths, &CABIN, PLATE_WIDTH, &scratch)?;
    let base = scratch.join(format!("{}_base.png", CABIN.name));
    let plate_path = cabin_plate(&drawn, &base, &scratch)?;
    copy_master(
        masters.as_deref(),
        &plate_path,
        "cabin_plate_master.png",
        "the ComfyUI cabin panorama on the Blender cyclorama, sRGB: SDXL's picture enlarged, its seam from the 4x upscale",
        &mut master_rows,
    );
    copy_master(
        masters.as_deref(),
        &base,
        "cabin_plate_base.png",
        "the picture SDXL drew, before its seam and its upscale (1408 x 704 px, sRGB)",
        &mut master_rows,
    );

    // 2. Blender: the studio as six cube faces.
    let cabin = cabin_light(&plate_path, &scratch)?;
    let params = json!({
        "out": scratch.to_string_lossy(),
        "seed": BLENDER_SEED,
        "size": FACE_SIZE,
        "fov": FACE_FOV_DEG,
        "samples": STUDIO_SAMPLES,
        "plate": cabin.to_string_lossy(),
        "plate_radiance": PLATE_RADIANCE,
        "panels": PANELS.iter().map(SoftBox::json).collect::<Vec<_>>(),
        "ring": json!({
            "elev_deg": RING_ELEV_DEG, "base": RING_BASE, "key": RING_KEY, "far": RING_FAR,
            "key_az": RING_KEY_AZ_DEG, "far_az": RING_FAR_AZ_DEG, "power": RING_POWER,
        }),
        "faces": FACES.iter().map(|(n, f, u)| json!([n, f, u])).collect::<Vec<_>>(),
    });
    let plate_bytes = crate::ctx::read(&cabin)?;
    let script = studio_script();
    let fp = fingerprint(&[script.as_bytes(), params.to_string().as_bytes(), &plate_bytes]);
    let fp_path = scratch.join("studio.fp");
    let faces_exist = FACES
        .iter()
        .all(|(n, _, _)| scratch.join(format!("studio_{n}.exr")).is_file());
    if faces_exist && std::fs::read_to_string(&fp_path).is_ok_and(|s| s == fp) {
        println!("  = blender studio (fresh)");
    } else {
        println!("  blender studio ({FACE_SIZE} px x 6 faces, four soft boxes)");
        blender::run(&ctx.paths, "carplay_island_studio", &script, &params)?;
        img::write_file(&fp_path, fp.as_bytes())?;
    }

    // 3. The octahedral environment map and its 16-bit master.
    let env_out = ctx.abs(&format!("{DIR}/studio_env.png"));
    let env_master = scratch.join("studio_env_master.png");
    let env_fp = fingerprint(&[fp.as_bytes(), b"carplay env v2"]);
    let env_fp_path = scratch.join("studio_env.fp");
    let env_fresh =
        env_out.is_file() && env_master.is_file() && std::fs::read_to_string(&env_fp_path).is_ok_and(|s| s == env_fp);
    let mut faces = Vec::with_capacity(FACES.len());
    for (name, _, _) in FACES {
        let file = format!("studio_{name}.exr");
        let path = scratch.join(&file);
        if !env_fresh {
            faces.push(img::load_exr(&path)?.to_channels(3));
        }
        copy_master(
            masters.as_deref(),
            &path,
            &file,
            "one cube face of the Blender studio, 32-bit float EXR, scene-linear radiance",
            &mut master_rows,
        );
    }
    if env_fresh {
        println!("  = environment map (fresh)");
    } else {
        println!("  environment map (4096 px octahedral)");
        let env = liquid_glass::environment(&faces);
        img::save_png(&liquid_glass::encode_env(&env), &env_out, false, true)?;
        img::save_png(&env, &env_master, true, false)?;
        img::write_file(&env_fp_path, env_fp.as_bytes())?;
    }
    copy_master(
        masters.as_deref(),
        &env_master,
        "studio_env_master.png",
        "`studio_env.png` as 16-bit linear radiance (white = radiance 16): the same octahedral picture",
        &mut master_rows,
    );

    // 4. Blender: the dial bodies, the scale's light and the car.
    let mut parts = Vec::new();
    let mut channel = None;
    for (name, ro, ri, legend, light) in DIALS {
        let params = json!({
            "out": scratch.to_string_lossy(),
            "seed": DIAL_SEED,
            "name": name,
            "size": DIAL_PX * DIAL_SCALE,
            "span": DIAL_PX,
            "samples": PART_SAMPLES,
            "ro": ro,
            "ri": ri,
            "swings": DIAL_SWINGS_DEG,
            "legend": if legend { LEGEND } else { "" },
            "font": ctx.abs(LEGEND_FONT).to_string_lossy(),
            "light": light,
        });
        let mut files: Vec<String> = (0..DIAL_SWINGS_DEG.len())
            .map(|k| format!("{name}_metal_{k}.png"))
            .collect();
        if light {
            files.push(format!("{name}_light.png"));
        }
        render(
            ctx,
            &scratch,
            &format!("carplay_island_{name}"),
            dial::SCRIPT,
            &params,
            &files,
        )?;
        for file in &files {
            copy_master(
                masters.as_deref(),
                &scratch.join(file),
                file,
                "a dial pass of the Blender scene, 16-bit",
                &mut master_rows,
            );
        }
        if light {
            let master = img::load(&scratch.join(format!("{name}_light.png")))?;
            channel = Some(light_picture(&master, ro, ri));
        }
        let Some(light) = &channel else {
            return Err(tool_err(
                "carplay_island",
                format!("no light is rendered for the {name} dial"),
            ));
        };
        let mut metal = Vec::with_capacity(DIAL_SWINGS_DEG.len());
        for file in files.iter().take(DIAL_SWINGS_DEG.len()) {
            let down = reduced(&img::load(&scratch.join(file))?, DIAL_SCALE);
            metal.push(tone(&down, METAL_TONE));
        }
        parts.push(Part::save_body(ctx, &format!("dial_{name}.png"), &metal, light)?);
    }
    let params = json!({
        "out": scratch.to_string_lossy(),
        "seed": CAR_SEED,
        "size": [CAR_PX[0] * CAR_SCALE, CAR_PX[1] * CAR_SCALE],
        "view": CAR_VIEW_M,
        "samples": PART_SAMPLES,
        "swings": CAR_SWINGS_M,
    });
    let files = ["car_0.png", "car_1.png", "car_2.png", BRAKE].map(str::to_owned);
    render(ctx, &scratch, "carplay_island_car", car::SCRIPT, &params, &files)?;
    // Every light key is exposed to the same brightness: in a corner the light moves over the car,
    // and the car never gets brighter or darker.
    for file in &files {
        let master = scratch.join(file);
        copy_master(
            masters.as_deref(),
            &master,
            file,
            "a pass of the plan-view car, 16-bit",
            &mut master_rows,
        );
        let down = reduced(&img::load(&master)?, CAR_SCALE);
        let level = light_of(&down).0;
        let graded = if file == BRAKE {
            down
        } else {
            graded(&down, car_curve(level))
        };
        parts.push(Part::save_car(ctx, file, graded)?);
    }
    // Only now, so that one bad picture never costs the renders after it.
    let faults: Vec<String> = parts.iter().filter_map(Part::fault).collect();
    if !faults.is_empty() {
        return Err(tool_err("carplay_island", faults.join("\n  ")));
    }

    // The cluster's own ledger.
    let env_kb = std::fs::metadata(&env_out).map_or(0, |m| m.len() / 1024);
    let mut md = String::from(
        "# CarplayIsland assets\n\nBuilt by `cargo run --release -p asset-forge -- --masters carplay_island build --set carplay_island` (recipe `tools/asset-forge/src/recipes/carplay_island.rs`). The glass is computed by the kit (`docs/specs/optics.md`); this file is what it reflects. The cluster uses the kit's analytic studio when the file is missing.\n\n## Runtime files (in git)\n\n| File | Kind | Size | Bytes | Generator (recipe + seed) | Licence | Used for |\n|---|---|---|---|---|---|---|\n",
    );
    let _ = writeln!(
        md,
        "| `studio_env.png` | environment, octahedral (z at the viewer in the centre), sRGB, white = radiance 16 | 4096x4096 | {env_kb} KB | blender:liquid_glass::STUDIO via carplay_island (Cycles, 6 faces {FACE_SIZE} px, fov {FACE_FOV_DEG}°, {STUDIO_SAMPLES} samples, seed={BLENDER_SEED}): four soft boxes (key high on the left at radiance {}, kick on the right, two fills); horizon ring 0..{RING_ELEV_DEG}°; cyclorama with the ComfyUI cabin plate (comfyui:carplay_island::CABIN through hero::texture::make_panorama: SDXL base 1.0 + refiner when installed, 1408x704, joined across the wrap, {PLATE_WIDTH}x{}, 4x-UltraSharp across the seam and a cubic filter elsewhere, seed={}, prompt=\"{}\") softened by {PLATE_SOFTEN_PX} px, {}% of its colour kept, at radiance {PLATE_RADIANCE}; resampled to octahedral, cleared round the viewer | CreativeML Open RAIL++-M output (SDXL plate); MIT (asset-forge) | what the island, the pane and the dials' sapphire reflect (`OpticalGlass` environment, gain 16) |",
        PANELS[0].radiance,
        PLATE_WIDTH / 2,
        CABIN.seed,
        CABIN.prompt,
        PLATE_KEEP_COLOUR * 100.0
    );
    for part in &parts {
        let _ = writeln!(md, "{}", part.row());
    }
    md.push_str("\n## 4K masters (`D:\\FH6\\dashes\\carplay_island\\masters\\`)\n\n| File | What it is |\n|---|---|\n");
    for r in master_rows {
        let _ = writeln!(md, "{r}");
    }
    img::write_file(&ctx.abs(&format!("{DIR}/ASSETS.md")), md.as_bytes())?;
    println!("  wrote {DIR}/ (studio_env.png, {} parts, ASSETS.md)", parts.len());
    Ok(())
}

impl SoftBox {
    /// Its frame: unit centre, long side at right angles to it, short side.
    fn frame(&self) -> [[f32; 3]; 3] {
        let c = unit(self.centre);
        let k = dot(self.along, c);
        let tx = unit([0, 1, 2].map(|i| self.along[i] - k * c[i]));
        let ty = [
            c[1] * tx[2] - c[2] * tx[1],
            c[2] * tx[0] - c[0] * tx[2],
            c[0] * tx[1] - c[1] * tx[0],
        ];
        [c, tx, ty]
    }

    /// The panel as `liquid_glass::STUDIO` reads it.
    fn json(&self) -> serde_json::Value {
        let [c, tx, ty] = self.frame();
        let radiance = [self.radiance; 3];
        json!({
            "name": self.name, "c": c, "tx": tx, "ty": ty, "half": self.half,
            "radiance": radiance, "soft": PANEL_SOFT, "ends": self.ends, "grid": false,
        })
    }
}

fn dot(a: [f32; 3], b: [f32; 3]) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn unit(v: [f32; 3]) -> [f32; 3] {
    let k = dot(v, v).sqrt().max(1e-6);
    v.map(|x| x / k)
}

/// Runs one Blender scene unless every file it writes is already there for the same script and
/// parameters.
fn render(
    ctx: &Ctx,
    scratch: &Path,
    name: &str,
    script: &str,
    params: &serde_json::Value,
    files: &[String],
) -> Result<()> {
    let fp = fingerprint(&[script.as_bytes(), params.to_string().as_bytes()]);
    let fp_path = scratch.join(format!("{name}.fp"));
    if files.iter().all(|f| scratch.join(f).is_file()) && std::fs::read_to_string(&fp_path).is_ok_and(|s| s == fp) {
        println!("  = blender {name} (fresh)");
        return Ok(());
    }
    println!("  blender {name} ({} passes)", files.len());
    blender::run(&ctx.paths, name, script, params)?;
    img::write_file(&fp_path, fp.as_bytes())?;
    Ok(())
}

/// The roll-off of `t` for linear luminance `y`.
fn shoulder(y: f32, t: Tone) -> f32 {
    let y = y * t.gain;
    let room = t.top - t.knee;
    if y <= t.knee {
        y
    } else {
        t.knee + room * (1.0 - (-(y - t.knee) / room).exp())
    }
}

/// The linear luminance of a pixel of an sRGB-encoded picture. `img::luma` decodes the pixel
/// itself: a value that is already linear would be decoded twice and read far too dark.
fn luminance(im: &Img, x: usize, y: usize) -> f32 {
    img::luma(im.get(x, y, 0), im.get(x, y, 1), im.get(x, y, 2))
}

/// Exposes a straight-alpha, sRGB-encoded picture through `t`, keeping its hues.
fn tone(im: &Img, t: Tone) -> Img {
    graded(im, |y| shoulder(y, t))
}

/// Takes a straight-alpha, sRGB-encoded picture through `curve`, which maps linear luminance to
/// linear luminance and is close to a line at 0, keeping its hues.
fn graded(im: &Img, curve: impl Fn(f32) -> f32) -> Img {
    Img::from_fn(im.w, im.h, 4, |x, y| {
        let l = luminance(im, x, y).max(1e-6);
        let k = curve(l) / l;
        let [r, g, b] = [0, 1, 2].map(|c| img::srgb_encode((img::srgb_decode(im.get(x, y, c)) * k).min(1.0)));
        [r, g, b, im.get(x, y, 3)]
    })
}

/// A straight-alpha, sRGB-encoded render master at `1 / k` of its size: [`img::box_down`] after a
/// blur of [`SOFTEN_PX`], in linear light and weighted by coverage as that is. The box alone turns
/// an edge thinner than a pixel, such as the chamfer round a dial, into a row of beads.
fn reduced(master: &Img, k: usize) -> Img {
    let last = master.c.max(1) - 1;
    let light = Img::from_fn(master.w, master.h, 4, |x, y| {
        let a = if master.c > 3 { master.get(x, y, 3) } else { 1.0 };
        let [r, g, b] = [0, 1, 2].map(|c: usize| img::srgb_decode(master.get(x, y, c.min(last))) * a);
        [r, g, b, a]
    });
    let soft = blur(&light, SOFTEN_PX * k as f32, false);
    let soft = Img::from_fn(soft.w, soft.h, 4, |x, y| {
        let a = soft.get(x, y, 3);
        let [r, g, b] = [0, 1, 2].map(|c| img::srgb_encode(soft.get(x, y, c) / a.max(1e-6)));
        [r, g, b, a]
    });
    img::box_down(&soft, k)
}

/// `y` with the mid tones brought up by `lift`.
fn lifted(y: f32, lift: Lift) -> f32 {
    let u = (y.max(1e-6) / lift.at).ln() / lift.width;
    y * (1.0 + lift.amount * (-0.5 * u * u).exp())
}

/// The car's exposure and grade for a light key: `level`, which 95 % of its lit pixels stay under,
/// comes out at [`CAR_P95`].
fn car_curve(level: f32) -> impl Fn(f32) -> f32 {
    let curve = |y: f32| shoulder(lifted(y, CAR_LIFT), CAR_TONE);
    // The curve only rises, so halving finds the exposure.
    let (mut lo, mut hi) = (0.0_f32, 1.0_f32);
    for _ in 0..24 {
        let mid = 0.5 * (lo + hi);
        if curve(mid) < CAR_P95 {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    let gain = hi / level.max(1e-4);
    move |y: f32| curve(y * gain)
}

/// The scale's light as a neutral picture at 1:1, normalised to the median of the lit floor
/// between the crests `ro` and `ri` (4K px), white at [`LIGHT_WHITE`] times that and rolled off
/// by [`LIGHT_TONE`].
fn light_picture(master: &Img, ro: f32, ri: f32) -> Img {
    let down = reduced(master, DIAL_SCALE);
    let half = DIAL_PX as f32 / 2.0;
    let mut floor = Vec::new();
    for y in 0..down.h {
        for x in 0..down.w {
            let r = (x as f32 + 0.5 - half).hypot(y as f32 + 0.5 - half);
            if r > ri + 12.0 && r < ro - 9.0 {
                floor.push(luminance(&down, x, y));
            }
        }
    }
    let median = percentile(&mut floor, 0.5).max(1e-4);
    Img::from_fn(down.w, down.h, 3, |x, y| {
        let v = img::srgb_encode(shoulder(luminance(&down, x, y) / median, LIGHT_TONE) / LIGHT_WHITE);
        [v, v, v, 1.0]
    })
}

/// The two hues of a dial's metal at luminance 1: above the middle of the picture under the key at
/// `rest`, and below it, where the metal mirrors the cooler kick. The dash puts them back (`METAL`
/// and `METAL_KICK` in its `hardware.rs`), because [`body`] is grey.
fn metal_hues(rest: &Img) -> [[f32; 3]; 2] {
    let half = rest.h / 2;
    [0..half, half..rest.h].map(|rows| {
        let mut sum = [0.0_f64; 3];
        let mut weight = 0.0_f64;
        for (y, x) in rows.flat_map(|y| (0..rest.w).map(move |x| (y, x))) {
            let l = f64::from(luminance(rest, x, y) * rest.get(x, y, 3));
            weight += l * l;
            for (c, sum) in sum.iter_mut().enumerate() {
                *sum += l * f64::from(img::srgb_decode(rest.get(x, y, c)) * rest.get(x, y, 3));
            }
        }
        sum.map(|v| (v / weight.max(1e-12)) as f32)
    })
}

/// One picture for a dial's body: red, green and blue are the light of its `metal` under the key at
/// −25°, 0 and +25° ([`DIAL_SWINGS_DEG`] holds them rest first), and alpha is the share of the
/// light under the picture that the channel keeps back, 1 less the scale's `light`. The dash lays it
/// over the light it draws and mixes the three by where the key stands (the kit's `Relight`).
fn body(metal: &[Img], light: &Img) -> Img {
    Img::from_fn(light.w, light.h, 4, |x, y| {
        let through = img::srgb_decode(light.get(x, y, 0)).clamp(0.0, 1.0);
        // The file's own 8 bits: the metal is divided by just the coverage it is multiplied with.
        let kept = ((1.0 - through) * 255.0).round() / 255.0;
        let [r, g, b] = [1, 0, 2].map(|k: usize| {
            let own = metal.get(k).map_or(0.0, |im| luminance(im, x, y) * im.get(x, y, 3));
            img::srgb_encode((own / kept.max(1.0 / 255.0)).min(1.0))
        });
        [r, g, b, kept]
    })
}

/// The `q` quantile of `values` (0 for none).
fn percentile(values: &mut [f32], q: f32) -> f32 {
    values.sort_unstable_by(f32::total_cmp);
    let last = values.len().saturating_sub(1);
    values.get((last as f32 * q).round() as usize).copied().unwrap_or(0.0)
}

/// How bright a picture's lit pixels are: the luminance 95 % of them stay under, and the
/// brightest one.
fn light_of(im: &Img) -> (f32, f32) {
    let mut lit = Vec::new();
    for y in 0..im.h {
        for x in 0..im.w {
            let l = luminance(im, x, y);
            if (im.c < 4 || im.get(x, y, 3) > 0.5) && l > 0.002 {
                lit.push(l);
            }
        }
    }
    let p95 = percentile(&mut lit, 0.95);
    (p95, lit.last().copied().unwrap_or(0.0))
}

/// How many times brighter red is than green in the lit pixel where it is the least; 0 when no
/// pixel is lit.
fn least_red(im: &Img) -> f32 {
    let mut least = f32::INFINITY;
    for y in 0..im.h {
        for x in 0..im.w {
            let a = if im.c < 4 { 1.0 } else { im.get(x, y, 3) };
            let [r, g] = [0, 1].map(|c| img::srgb_decode(im.get(x, y, c)) * a);
            if r.max(g) > 0.002 {
                least = least.min(r / g.max(1e-6));
            }
        }
    }
    if least.is_finite() {
        least
    } else {
        0.0
    }
}

/// How bright a picture that never moves is, and why Asset check would send it back.
#[derive(Debug, Clone, Default)]
struct Light {
    p95: f32,
    max: f32,
    faults: Vec<String>,
}

impl Light {
    /// Measures `im`. A part that never moves must keep the static rule and pass the plate gate:
    /// the fix for a fault is its light or its [`Tone`], never a looser rule.
    fn of(name: &str, im: &Img) -> Self {
        let (p95, max) = light_of(im);
        let report = gate::check(im, Level::Normal);
        println!("  {name}: {report}");
        let mut faults = report.faults();
        if p95 > STATIC_P95 {
            faults.push(format!("95 % of its lit pixels stay under {p95:.3}, not {STATIC_P95}"));
        }
        Self { p95, max, faults }
    }

    /// The brighter of two, with the faults of both.
    fn or(mut self, other: Self) -> Self {
        self.faults.extend(other.faults);
        Self {
            p95: self.p95.max(other.p95),
            max: self.max.max(other.max),
            ..self
        }
    }
}

/// `im` with a noise of one 8-bit step, so that a smooth dark gradient shows no rings.
fn dithered(mut im: Img) -> Img {
    img::dither_8bit(&mut im, DIAL_SEED as u32);
    im
}

/// `im` as its file holds it, in 8 bits.
fn stored(mut im: Img) -> Img {
    for v in &mut im.data {
        *v = (*v * 255.0).round() / 255.0;
    }
    im
}

/// One runtime picture and what the ledger says about it.
struct Part {
    file: String,
    size: (usize, usize),
    bytes: u64,
    /// What its channels hold.
    kind: &'static str,
    /// The scene it comes from, that scene's seed and how much larger the master is.
    scene: (&'static str, u64, usize),
    /// What was done to the picture after it was reduced.
    grade: String,
    light: Light,
    what: String,
}

impl Part {
    /// Writes the body of a dial: [`body`] of its `metal` and the scale's `light`. Each position of
    /// the key is measured by itself, as the driver sees it.
    fn save_body(ctx: &Ctx, file: &str, metal: &[Img], light: &Img) -> Result<Self> {
        let seen = metal
            .iter()
            .zip(DIAL_SWINGS_DEG)
            .fold(Light::default(), |worst, (im, deg)| {
                worst.or(Light::of(
                    &format!("{file} with the key at {deg} deg"),
                    &stored(dithered(im.clone())),
                ))
            });
        let hues = metal.first().map_or([[1.0; 3]; 2], metal_hues);
        let [key, kick] = hues.map(|[r, g, b]| format!("{r:.3}, {g:.3}, {b:.3}"));
        Self {
            file: file.to_owned(),
            size: (light.w, light.h),
            bytes: 0,
            kind: "packed, sRGB, straight alpha",
            scene: ("dial", DIAL_SEED, DIAL_SCALE),
            grade: String::new(),
            light: seen,
            what: format!(
                "dial body: red, green and blue are its metal under the key at -25, 0 and +25 deg, in grey (hue at luminance 1, put back by the dash: {key} towards the key, {kick} away from it), alpha is what the channel keeps back of the light under it (all of it but the scale's own light, white = {LIGHT_WHITE:.2} x the floor's median); one fill over the dash's live light"
            ),
        }
        .write(ctx, stored(dithered(body(metal, light))))
    }

    /// Writes one picture of the car.
    fn save_car(ctx: &Ctx, file: &str, im: Img) -> Result<Self> {
        let brake = file == BRAKE;
        // One step of noise in the green would turn the faintest red of the lamps grey.
        let im = stored(if brake { im } else { dithered(im) });
        let light = if brake {
            let (p95, max) = light_of(&im);
            let red = least_red(&im);
            let faults = (red < BRAKE_RED)
                .then(|| format!("red is only {red:.1} times brighter than green, not {BRAKE_RED}"))
                .into_iter()
                .collect();
            Light { p95, max, faults }
        } else {
            Light::of(file, &im)
        };
        let Lift { amount, at, .. } = CAR_LIFT;
        let (grade, what) = if brake {
            (
                String::new(),
                "the brake lamps alone and the light they throw, added by the brake pedal",
            )
        } else {
            (
                format!(", exposed for a p95 of {CAR_P95}, its mid tones lifted by {amount} round {at}"),
                "plan-view car under one light key (rest, left, right), cross-faded by the virtual light",
            )
        };
        Self {
            file: file.to_owned(),
            size: (im.w, im.h),
            bytes: 0,
            kind: "sprite, sRGB, straight alpha",
            scene: ("car", CAR_SEED, CAR_SCALE),
            grade,
            light,
            what: what.to_owned(),
        }
        .write(ctx, im)
    }

    fn write(mut self, ctx: &Ctx, im: Img) -> Result<Self> {
        self.bytes = img::save_png(&im, &ctx.abs(&format!("{DIR}/{}", self.file)), false, true)?;
        println!(
            "  {}: {}x{}, p95 {:.3}, brightest {:.3}, {} KB",
            self.file,
            im.w,
            im.h,
            self.light.p95,
            self.light.max,
            self.bytes / 1024
        );
        Ok(self)
    }

    /// Its faults in one line, if it has any.
    fn fault(&self) -> Option<String> {
        let faults = &self.light.faults;
        (!faults.is_empty()).then(|| format!("{}: {}", self.file, faults.join("; ")))
    }

    /// The ledger's row.
    fn row(&self) -> String {
        let (script, seed, scale) = self.scene;
        let light = if self.file == BRAKE {
            String::new()
        } else {
            let Light { p95, max, .. } = self.light;
            format!(" (relative luminance: p95 {p95:.3}, brightest {max:.3})")
        };
        format!(
            "| `{}` | {} | {}x{} | {} KB | blender:carplay_island::{script} (Cycles, {PART_SAMPLES} samples, seed={seed}), box-filtered from the {scale}x master{} | MIT (asset-forge) | {}{light} |",
            self.file,
            self.kind,
            self.size.0,
            self.size.1,
            self.bytes / 1024,
            self.grade,
            self.what
        )
    }
}

/// The cabin plate: [`own_grain`] of the panorama `drawn` by the shared step and SDXL's first
/// picture `base`, held to the same tests as every panorama.
fn cabin_plate(drawn: &Path, base: &Path, scratch: &Path) -> Result<PathBuf> {
    let base = img::load(base)?.to_channels(3);
    let plate = own_grain(&base, &img::load(drawn)?.to_channels(3));
    let mut report = tile::vet(&plate, Wrap::Panorama);
    report.drift = Some(tile::drift(&base, &plate, SEAM_KEPT, Wrap::Panorama));
    println!("  cabin_plate.png: {report}");
    let faults = report.faults();
    if !faults.is_empty() {
        return Err(tool_err(
            "carplay_island",
            format!("cabin_plate.png: {}", faults.join("; ")),
        ));
    }
    let out = scratch.join("cabin_plate.png");
    img::save_png(&plate, &out, false, true)?;
    Ok(out)
}

/// The panorama `drawn` with the grain that SDXL drew: `base`, enlarged, everywhere but round the
/// seam, which only `drawn` has joined. The 4x upscaler makes hard ridges of a fine weave, such as
/// that of the seats.
fn own_grain(base: &Img, drawn: &Img) -> Img {
    let own = enlarge(&tile::roll(base, Wrap::Panorama), drawn.w, drawn.h);
    let seam = tile::seam_mask(drawn.w, drawn.h, SEAM_KEPT, Wrap::Panorama);
    Img::from_fn(drawn.w, drawn.h, 3, |x, y| {
        let k = seam.get(x, y, 0);
        let [r, g, b] = [0, 1, 2].map(|ch| own.get(x, y, ch) * (1.0 - k) + drawn.get(x, y, ch) * k);
        [r, g, b, 1.0]
    })
}

/// A picture that repeats left to right, enlarged to `w` x `h` px by a Catmull-Rom filter.
fn enlarge(src: &Img, w: usize, h: usize) -> Img {
    // The source pixel before the centre of pixel `v` of `n`, and the weights of the four round it.
    let taps = |v: usize, n: usize, from: usize| -> (isize, [f32; 4]) {
        let at = (v as f32 + 0.5) * from as f32 / n as f32 - 0.5;
        let t = at - at.floor();
        let weights = [
            ((-0.5 * t + 1.0) * t - 0.5) * t,
            (1.5 * t - 2.5) * t * t + 1.0,
            ((-1.5 * t + 2.0) * t + 0.5) * t,
            (0.5 * t - 0.5) * t * t,
        ];
        (at.floor() as isize - 1, weights)
    };
    let columns: Vec<_> = (0..w).map(|x| taps(x, w, src.w)).collect();
    let rows: Vec<_> = (0..h).map(|y| taps(y, h, src.h)).collect();
    Img::from_fn(w, h, src.c, |x, y| {
        let ((x0, across), (y0, down)) = (columns[x], rows[y]);
        let mut out = [0.0_f32; 4];
        for (j, ky) in (0..).zip(down) {
            let sy = (y0 + j).clamp(0, src.h as isize - 1);
            for (i, kx) in (0..).zip(across) {
                for (ch, v) in out.iter_mut().enumerate().take(src.c) {
                    *v += kx * ky * src.get_wrap(x0 + i, sy, ch);
                }
            }
        }
        out.map(|v| v.clamp(0.0, 1.0))
    })
}

/// The cabin plate as the cyclorama shows it: blurred by [`PLATE_SOFTEN_PX`] in linear light, with
/// [`PLATE_KEEP_COLOUR`] of its colour. A quarter of the plate's size holds all that is left of it.
fn cabin_light(plate: &Path, scratch: &Path) -> Result<PathBuf> {
    const SHRINK: usize = 4;
    let out = scratch.join("cabin_light.png");
    let small = img::box_down(&img::load(plate)?.to_channels(3), SHRINK);
    let sigma = PLATE_SOFTEN_PX / SHRINK as f32;
    // The panorama meets itself at its left and right edges, but not at its top and bottom ones.
    let pad = (3.0 * sigma).ceil() as usize;
    let wide = Img::from_fn(small.w + 2 * pad, small.h, 3, |x, y| {
        let sx = (x + small.w - pad) % small.w;
        let [r, g, b] = [0, 1, 2].map(|ch| img::srgb_decode(small.get(sx, y, ch)));
        [r, g, b, 1.0]
    });
    let soft = blur(&wide, sigma, false);
    let light = Img::from_fn(small.w, small.h, 3, |x, y| {
        let rgb = [0, 1, 2].map(|ch| soft.get(x + pad, y, ch));
        let grey = 0.2126 * rgb[0] + 0.7152 * rgb[1] + 0.0722 * rgb[2];
        let [r, g, b] = rgb.map(|v| img::srgb_encode(grey + (v - grey) * PLATE_KEEP_COLOUR));
        [r, g, b, 1.0]
    });
    img::save_png(&light, &out, false, true)?;
    Ok(out)
}

/// Copies a master to the `--masters` folder (when given) and notes it for the ledger.
fn copy_master(masters: Option<&Path>, src: &Path, name: &str, what: &str, rows: &mut Vec<String>) {
    let state = match masters {
        Some(dir) => match std::fs::copy(src, dir.join(name)) {
            Ok(_) => "",
            Err(e) => {
                eprintln!("  master {name} not copied: {e}");
                " (not copied: see the build log)"
            }
        },
        None => " (not copied: no `--masters` folder)",
    };
    rows.push(format!("| `{name}` | {what}{state} |"));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_soft_box_has_a_square_frame_and_stays_clear_of_the_viewer_cone() {
        for p in &PANELS {
            let [c, tx, ty] = p.frame();
            for v in [c, tx, ty] {
                assert!((dot(v, v) - 1.0).abs() < 1e-5, "{}", p.name);
            }
            assert!(dot(c, tx).abs() < 1e-5 && dot(c, ty).abs() < 1e-5 && dot(tx, ty).abs() < 1e-5);
            // The octahedral map is black within 45° of the viewer: no corner may reach in there.
            for (a, b) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
                let corner = unit([0, 1, 2].map(|i| c[i] + a * p.half[0] * tx[i] + b * p.half[1] * ty[i]));
                assert!(corner[2] < 45.0_f32.to_radians().cos(), "{} corner {corner:?}", p.name);
            }
        }
    }

    #[test]
    fn no_soft_box_reaches_into_its_neighbours_light() {
        // Round the screen from the key's far end: where each box begins and ends, in degrees.
        let span = |p: &SoftBox| {
            let [c, tx, _] = p.frame();
            let azimuth = |a: f32| {
                let end = [0, 1].map(|i| c[i] + a * p.half[0] * tx[i]);
                end[1].atan2(end[0]).to_degrees()
            };
            let middle = c[1].atan2(c[0]).to_degrees();
            let turn = |to: f32| (to - middle + 540.0).rem_euclid(360.0) - 180.0;
            let (a, b) = (turn(azimuth(-1.0)), turn(azimuth(1.0)));
            (middle, a.min(b), a.max(b))
        };
        for (i, p) in PANELS.iter().enumerate() {
            for q in &PANELS[i + 1..] {
                let ((mp, _, _), (mq, _, _)) = (span(p), span(q));
                let gap = (mq - mp + 540.0).rem_euclid(360.0) - 180.0;
                let (near, far) = if gap > 0.0 { (p, q) } else { (q, p) };
                let reach = span(near).2 - span(far).1;
                assert!(
                    reach < gap.abs(),
                    "{} and {} overlap: {reach} of {} degrees",
                    p.name,
                    q.name,
                    gap.abs()
                );
            }
        }
    }

    #[test]
    fn the_studio_script_has_its_one_changed_line() {
        assert_eq!(liquid_glass::STUDIO.matches(EVEN_BORDER).count(), 1);
        let script = studio_script();
        assert_eq!(script.matches(FADING_ENDS).count(), 1);
        assert_eq!(script.matches(EVEN_BORDER).count(), 0);
    }

    #[test]
    fn the_shoulder_is_smooth_monotone_and_never_passes_its_top() {
        for t in [METAL_TONE, CAR_TONE] {
            let mut last = -1.0;
            for i in 0..=400 {
                let y = shoulder(i as f32 * 0.01, t);
                assert!(y >= last && y <= t.top, "{y} after {last}");
                last = y;
            }
            let (a, b) = (
                shoulder((t.knee - 1e-3).max(0.0) / t.gain, t),
                shoulder((t.knee + 1e-3) / t.gain, t),
            );
            assert!((b - a - 2e-3).abs() < 1.1e-3, "a step at the knee: {a} to {b}");
        }
    }

    #[test]
    fn the_scales_light_never_carries_a_legend() {
        assert!(DIALS.iter().all(|&(_, _, _, legend, light)| !(legend && light)));
        assert_eq!(DIALS.iter().filter(|d| d.4).count(), 2);
        assert!(DIALS[0].4, "the first dial has no light before it to take");
    }

    #[test]
    fn a_dials_body_gives_back_its_metal_under_every_light_and_the_light_of_its_scale() {
        // Three keys with one hue, over a channel that lets through nothing, a little, most.
        let grey = [[0.02, 0.20], [0.05, 0.11], [0.10, 0.03]];
        let hue = [0.9, 1.0, 1.0 + 0.1 * 0.2126 / 0.0722];
        let through = [0.0, 0.3, 0.92];
        let metal = grey.map(|row| {
            Img::from_fn(3, 2, 4, |x, y| {
                let l = row[y] * (1.0 - through[x]);
                let [r, g, b] = hue.map(|h| img::srgb_encode(h * l));
                [r, g, b, 1.0]
            })
        });
        let light = Img::from_fn(3, 2, 3, |x, _| {
            let v = img::srgb_encode(through[x]);
            [v, v, v, 1.0]
        });
        let packed = body(&metal, &light);
        for (y, x) in (0..2).flat_map(|y| (0..3).map(move |x| (y, x))) {
            let kept = packed.get(x, y, 3);
            assert!((1.0 - kept - through[x]).abs() < 0.5 / 255.0 + 1e-5, "{x}: {kept}");
            for (channel, key) in [1, 0, 2].into_iter().enumerate() {
                let own = img::srgb_decode(packed.get(x, y, channel)) * kept;
                let want = grey[key][y] * (1.0 - through[x]);
                assert!((own - want).abs() < 1e-4, "{x}, {y}, key {key}: {own} not {want}");
            }
        }
        for found in metal_hues(&metal[0]) {
            assert!(found.iter().zip(hue).all(|(f, h)| (f - h).abs() < 1e-3), "{found:?}");
        }
    }

    #[test]
    fn the_cars_grade_rises_and_lifts_only_the_mid_tones() {
        let plain = |y: f32| shoulder(y, CAR_TONE);
        let mut before = 0.0;
        for i in 1..=600 {
            let y = 0.001 * i as f32;
            let graded = shoulder(lifted(y, CAR_LIFT), CAR_TONE);
            assert!(graded > before, "falls at {y}");
            before = graded;
        }
        for (y, least, most) in [(0.012, 1.0, 1.02), (0.08, 1.3, 1.4), (0.35, 1.0, 1.03)] {
            let gain = shoulder(lifted(y, CAR_LIFT), CAR_TONE) / plain(y);
            assert!(gain >= least && gain <= most, "{y}: {gain}");
        }
    }

    #[test]
    fn every_light_key_of_the_car_comes_out_equally_bright() {
        let car = |bright: f32| {
            Img::from_fn(64, 4, 4, |x, _| {
                let v = img::srgb_encode(bright * (x as f32 + 1.0) / 64.0);
                [v, v, v, 1.0]
            })
        };
        for bright in [0.05, 0.3, 0.6, 0.9] {
            let key = car(bright);
            let got = light_of(&graded(&key, car_curve(light_of(&key).0))).0;
            assert!((got - CAR_P95).abs() < 0.002, "{bright}: {got}");
        }
        const { assert!(CAR_P95 < STATIC_P95) };
    }

    #[test]
    fn a_white_lamp_a_veil_or_a_dark_lamp_is_no_brake_light() {
        let lamp = |r: f32, g: f32| {
            Img::from_fn(4, 1, 4, |x, _| match x {
                0 => [r, g, g, 1.0].map(img::srgb_encode),
                _ => [0.0, 0.0, 0.0, 1.0],
            })
        };
        assert!(least_red(&lamp(0.3, 0.02)) >= BRAKE_RED);
        for (r, g) in [(0.9, 0.4), (0.01, 0.01), (0.0, 0.0)] {
            assert!(least_red(&lamp(r, g)) < BRAKE_RED, "{r} and {g}");
        }
    }

    #[test]
    fn the_light_picture_keeps_its_floor_and_the_shape_of_its_crests() {
        // A flat grey master: every floor pixel is the median, so it lands at 1 / LIGHT_WHITE.
        let side = DIAL_PX * DIAL_SCALE;
        let master = Img::from_fn(side, side, 3, |_, _| [0.5, 0.5, 0.5, 1.0]);
        let im = light_picture(&master, 207.9, 127.9);
        let v = img::srgb_decode(im.get(DIAL_PX / 2, 80, 0));
        assert!((v - 1.0 / LIGHT_WHITE).abs() < 0.01, "{v}");
        let mut last = 0.0;
        for k in 0..=16 {
            let v = shoulder(0.1 * k as f32, LIGHT_TONE);
            assert!(v < LIGHT_WHITE && (k == 0 || v > last + 0.001), "{k}: {v}");
            last = v;
        }
    }

    #[test]
    fn the_cabin_plate_keeps_the_grain_sdxl_drew_and_the_joined_seam() {
        // SDXL drew a fine weave; the upscale is one even grey.
        let weave = |x: usize, y: usize| if (x / 2 + y / 2).is_multiple_of(2) { 0.6 } else { 0.3 };
        let base = Img::from_fn(352, 176, 3, |x, y| [weave(x, y); 4]);
        let drawn = Img::from_fn(1024, 512, 3, |_, _| [0.9; 4]);
        let plate = own_grain(&base, &drawn);
        assert_eq!((plate.w, plate.h), (drawn.w, drawn.h));
        let rolled = tile::roll(&base, Wrap::Panorama);
        let (mut apart, mut n) = (0.0_f32, 0.0_f32);
        for y in 0..plate.h {
            assert!((plate.get(512, y, 0) - 0.9).abs() < 1e-3, "the seam at {y}");
            for x in 0..300 {
                // Bilinear reading of SDXL's own picture at the same place.
                let at = |v: usize| (v as f32 + 0.5) * 352.0 / 1024.0;
                apart += (plate.get(x, y, 0) - rolled.sample(at(x), at(y), 0, true)).abs();
                n += 1.0;
            }
            // The two ends are neighbours: no step between them that the weave does not have.
            assert!(
                (plate.get(0, y, 0) - plate.get(1023, y, 0)).abs() < 0.2,
                "the wrap at {y}"
            );
        }
        assert!(apart / n < 0.05, "{} from SDXL's weave", apart / n);
    }

    #[test]
    fn a_line_thinner_than_a_pixel_loses_its_beads_and_none_of_its_light() {
        // A line half a small pixel wide that climbs one small pixel in ten.
        let (k, side) = (4, 160);
        let master = Img::from_fn(side, side, 4, |x, y| {
            let on = (y as f32 - 70.0 - 0.1 * x as f32).abs() < 1.0;
            let v = if on { 0.8 } else { 0.0 };
            [v, v, v, 1.0]
        });
        // The brightest pixel of each column, and all the light, away from the borders.
        let measure = |im: &Img| {
            let column = |x: usize| (0..im.h).map(move |y| (x, y));
            let (mut low, mut high, mut sum) = (f32::MAX, 0.0_f32, 0.0_f32);
            for x in 8..im.w - 8 {
                let peak = column(x).map(|(x, y)| luminance(im, x, y)).fold(0.0, f32::max);
                (low, high) = (low.min(peak), high.max(peak));
                sum += column(x).map(|(x, y)| luminance(im, x, y)).sum::<f32>();
            }
            (high / low, sum)
        };
        let (boxed, soft) = (measure(&img::box_down(&master, k)), measure(&reduced(&master, k)));
        assert!(
            boxed.0 > 1.6 && soft.0 < 0.85 * boxed.0,
            "beads: {} from {}",
            soft.0,
            boxed.0
        );
        assert!(
            (soft.1 / boxed.1 - 1.0).abs() < 0.01,
            "light: {} from {}",
            soft.1,
            boxed.1
        );
    }

    #[test]
    fn a_percentile_of_nothing_is_zero() {
        assert_eq!(percentile(&mut [], 0.95), 0.0);
        assert_eq!(percentile(&mut [3.0, 1.0, 2.0], 0.5), 2.0);
    }
}
