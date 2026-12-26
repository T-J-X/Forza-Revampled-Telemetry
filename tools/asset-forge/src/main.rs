//! asset-forge: rebuilds FH6 WheelDash's textures, flipbooks, models, logos and fonts into
//! `assets/` from Blender recipes, ComfyUI workflows, exact-maths generators and pinned sources.
//!
//! ```text
//! cargo run --release -p asset-forge -- doctor
//! cargo run --release -p asset-forge -- build [--set glass|fluid|scifi|classic|adas|logos|fonts|comfy|<cluster set>] [--force] [--only <job>]
//! cargo run --release -p asset-forge -- sheet      # rewrite assets/contact-sheet.html and ASSETS.md
//! cargo run --release -p asset-forge -- hero-smoke # one small GPU render: Blender path health check
//! cargo run --release -p asset-forge -- hero-scrim <out_dir> [--texture <png>] # the forged-carbon scrim plate and its edge kit
//! cargo run --release -p asset-forge -- hero-scene <scene.json> <out_dir> --set rigs.key.power=0.8 ... # try a look, no build
//! cargo run --release -p asset-forge -- texture <name> <out_dir> [size] [seed] # one cookbook texture or environment, or computed forged carbon (the only one with a seed), no ledger change
//! cargo run --release -p asset-forge -- texture --list # list recipes and seeds, without GPU tools
//! cargo run --release -p asset-forge -- tile-vet <png>...  # does a tile wrap, with no copied border and no stamp?
//! cargo run --release -p asset-forge -- gate <png or folder>... [--level normal|print|live] [--rim cx,cy,inner,outer] # would these plates come back?
//! ```
//! `--sketch <folder>` before any command that renders draws its first scene that is not up to date into
//! that folder instead, in half a minute and without the card, and stops ([`hero::sketch`]): shape,
//! heights, layout and lamps, before a job queues.
//!
//! `build` is idempotent: a job is skipped when its fingerprint (recipe source, parameters,
//! seed) matches `assets/forge.lock.json` and its files exist.
//!
//! GPU jobs run on one of two lanes. `--lane cloud` (or `FH6_GPU_LANE=cloud`) before any command
//! sends its ComfyUI and Blender work to the rented pod; `cloud` manages that pod. `--masters
//! <snake_name>` also copies the 4K outputs to the dash's Google Drive masters folder.
//!
//! ```text
//! cargo run --release -p asset-forge -- cloud setup|up|down|status|spend|doctor
//! cargo run --release -p asset-forge -- --lane cloud --masters <snake_name> build --set <name>
//! cargo run --release -p asset-forge -- [--lane cloud] selftest
//! ```

mod blender;
mod cloud;
mod comfy;
mod ctx;
mod error;
// The hero library is shared: each cluster recipe uses the parts it needs, so not every builder
// has a caller inside this binary at any one time.
#[allow(dead_code)]
mod hero;
mod img;
mod ktx2w;
mod lane;
mod ledger;
mod net;
mod paths;
mod prebuild;
mod procedural;
mod recipes;
mod scrim_plate;
mod selftest;
mod sets;
mod sheet;
mod svg;
mod turn;

use error::{ForgeError, Result};
use std::path::Path;
use std::process::ExitCode;

const SETS: &[&str] = &[
    "glass",
    "fluid",
    "scifi",
    "classic",
    "adas",
    "fonts",
    "logos",
    "comfy",
    "tesla_adas",
    "gt7_hood_pro",
    "retro_cyber",
    "bosch_ddu",
    "liquid_glass",
    "porsche_analog",
    "osd",
    "vision_spatial_glass",
    "amg_mbux_superscreen",
    "drift_glass",
    "glyph_dot_matrix",
    "pagani_horologerie",
    "bugatti_tourbillon",
    "lfa_v10_nurburgring",
    "koenigsegg_gyro",
    "valkyrie_lmp1",
    "gt7_modular_tripod",
    "windshield_hud",
    "ar_nav_wayfinder",
    "f35_helmet_hmd",
    "synthwave_outrun",
    "eva_bio_sync",
    "chrono_event_horizon",
    "neural_cyber_synapse",
    "solaris_warp_core",
    "aero_plasma_blade",
    "shibuya_chromatic_prisma",
    "kinetic_liquid_metal",
    "cymatic_resonance_field",
    "chrono_multiverse",
    "lumen_etch",
    "vernier_loupe",
    "dichroic_louvre",
    "fibre_optic_corona",
    "aperture_nine",
    "aero_smoke_tunnel",
    "rattrapante_sector",
    "sapphire_mystery",
    "rack_focus",
    "bionic_spaceframe",
    "geodesic_well",
    "lightpainter",
    "tread_seismograph",
    "star_sail_origami",
    "arc_ladder_cascade",
    "aurora_veil",
    "isochromatic_load_path",
    "abyssal_shear_bloom",
    "harmonograph_drive",
    "amg_mbux_supersport",
    "skyline_r34_mfd",
    "vision_petals",
    "amg_one_f1",
    "carplay_island",
    "gt3_rs_apogee",
    "gt7_cockpit_pro",
    "liquid_morph",
    "amg_mbux_track_pace",
    "gtr_nismo_mfd",
    "sim_input_trace",
    "lorenz_butterfly",
    "amg_mbux_classic",
    "suminagashi_marble",
    "t50_floodlit",
    "hakosuka_s20",
    "sim_pit_wall",
    "kaleidoscope_mirror",
    "revuelto_corsa",
    "z_nismo_sport",
    "golden_angle",
    "mclaren_slim_display",
    "hopf_fibration",
    "hyperbolic_tiles",
    "faraday_mandala",
    "twin_dial_charm",
];

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let done = run(&args);
    blender::close();
    match done {
        Ok(()) | Err(ForgeError::Sketched(_)) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("asset-forge: {e}");
            ExitCode::FAILURE
        }
    }
}

/// Takes `--lane <local|cloud>`, `--masters <snake_name>` and `--sketch <folder>` out of the arguments
/// (they may stand anywhere) and applies them, or `FH6_GPU_LANE` and `FH6_MASTERS` for the first two
/// when they are absent.
fn globals(paths: &mut paths::Paths, args: &[String]) -> Result<Vec<String>> {
    globals_from(
        paths,
        args,
        std::env::var("FH6_GPU_LANE").ok(),
        std::env::var("FH6_MASTERS").ok(),
    )
}

/// [`globals`] with the two environment variables passed in, so tests do not depend on the
/// environment they run in.
fn globals_from(
    paths: &mut paths::Paths,
    args: &[String],
    env_lane: Option<String>,
    env_masters: Option<String>,
) -> Result<Vec<String>> {
    let mut lane = env_lane;
    let mut masters = env_masters.filter(|m| !m.trim().is_empty());
    let mut rest = Vec::with_capacity(args.len());
    let mut it = args.iter();
    while let Some(arg) = it.next() {
        match arg.as_str() {
            flag @ ("--lane" | "--masters" | "--sketch") => {
                let value = it
                    .next()
                    .cloned()
                    .ok_or_else(|| ForgeError::Usage(format!("{flag} needs a value")))?;
                match flag {
                    "--lane" => lane = Some(value),
                    "--masters" => masters = Some(value),
                    _ => paths.sketch = Some(value.into()),
                }
            }
            _ => rest.push(arg.clone()),
        }
    }
    if let Some(lane) = lane {
        paths.lane = lane::Lane::parse(&lane)?;
    }
    if let Some(name) = masters {
        paths.masters = Some(lane::masters_dir(name.trim())?);
    }
    Ok(rest)
}

fn run(args: &[String]) -> Result<()> {
    let mut paths = paths::Paths::discover();
    let args = globals(&mut paths, args)?;
    // A folder outside a checkout (`gate` runs on any) gets no scratch folder of its own.
    let in_checkout = paths.root.join("Cargo.toml").is_file();
    let _in_use = in_checkout.then(|| turn::use_folder(&paths.scratch));
    let result = dispatch(&paths, &args);
    // Closes the forward to the pod, if this run opened one. The pod's idle clock starts here.
    cloud::close();
    result
}

/// True for the copy in `Dash_Tools\bin`, which any chat may run for `hero-scene` and `gate`.
fn is_shared_copy(paths: &paths::Paths) -> bool {
    let here = std::env::current_exe().ok().and_then(|p| p.canonicalize().ok());
    let shared = paths.tools.join("bin").canonicalize().ok();
    shared.is_some() && here.as_deref().and_then(std::path::Path::parent) == shared.as_deref()
}

fn dispatch(paths: &paths::Paths, args: &[String]) -> Result<()> {
    let paths = paths.clone();
    match args.first().map(String::as_str) {
        // It has the recipes of `main`, so a dash that built with it would get those, not its own.
        Some(command @ ("build" | "prebuild" | "sheet")) if is_shared_copy(&paths) => Err(ForgeError::Usage(format!(
            "{command} needs the asset-forge of your own branch (cargo build --release -p asset-forge): this shared copy has the recipes of main"
        ))),
        Some("doctor") if paths.lane == lane::Lane::Cloud => cloud::cli(&paths, &["doctor".to_owned()]),
        Some("doctor") => doctor(&paths),
        Some("cloud") => cloud::cli(&paths, &args[1..]),
        Some("selftest") => selftest::run(&paths),
        Some("build") => {
            let mut set: Option<String> = None;
            let mut force = false;
            let mut only = None;
            let mut it = args.iter().skip(1);
            while let Some(a) = it.next() {
                match a.as_str() {
                    "--set" => set = it.next().cloned(),
                    "--force" => force = true,
                    "--only" => only = it.next().cloned(),
                    other => return Err(ForgeError::Usage(format!("unknown build flag {other}"))),
                }
            }
            if let Some(s) = &set {
                if !SETS.contains(&s.as_str()) {
                    return Err(ForgeError::Usage(format!("--set must be one of {}", SETS.join("|"))));
                }
            }
            let mut ctx = ctx::Ctx::new(paths, force, only)?;
            for s in SETS {
                if set.as_deref().is_some_and(|want| want != *s) {
                    continue;
                }
                println!("[{s}]");
                sets::build(&mut ctx, s)?;
            }
            ctx.ledger.save()?;
            sheet::write(&ctx.paths, &ctx.ledger)?;
            println!("ledger and contact sheet updated");
            Ok(())
        }
        Some("prebuild") => prebuild::cli(&paths, &args[1..]),
        Some("texture") => texture(&paths, &args[1..]),
        Some("tile-vet") => tile_vet(&args[1..]),
        Some("hero-demo") => hero::demo::run(&paths, args.iter().any(|a| a == "--preview")),
        Some("hero-smoke") => hero::smoke::run(&paths, args.iter().any(|a| a == "--cpu-ok")),
        Some("hero-proof") => {
            let (Some(name), Some(out)) = (args.get(1), args.get(2)) else {
                return Err(ForgeError::Usage(format!(
                    "asset-forge hero-proof <{}> <out_dir>",
                    hero::smoke::PROOFS.join("|")
                )));
            };
            hero::smoke::proof(&paths, name, std::path::Path::new(out))
        }
        Some("gate") => hero::gate::cli(&args[1..]),
        Some("hero-scene") => hero::look::cli(&paths, &args[1..]),
        Some("hero-scrim") => {
            let Some(out) = args.get(1) else {
                return Err(ForgeError::Usage(
                    "asset-forge hero-scrim <out_dir> [--texture <png>] [--direction <png>] [--tile <px>] [--only <scene>] [--sky <share>] [--fibre-rough <r>] [--fibre-dark <f0>] [--fibre-light <f0>] [--frost-fibre-rough <r>] [--frost-fibre-light <f0>] [--preview]".into(),
                ));
            };
            let flag = |k: &str| args.iter().position(|a| a == k).and_then(|i| args.get(i + 1));
            let num = |k: &str, d: f32| flag(k).and_then(|t| t.parse::<f32>().ok()).unwrap_or(d);
            let d = hero::scrim::Look::default();
            let look = hero::scrim::Look {
                sky: num("--sky", d.sky),
                rough: num("--fibre-rough", d.rough),
                dark: num("--fibre-dark", d.dark),
                light: num("--fibre-light", d.light),
                frost: num("--frost-fibre-rough", d.frost),
                frost_light: num("--frost-fibre-light", d.frost_light),
            };
            hero::scrim::run(
                &paths,
                std::path::Path::new(out),
                &hero::scrim::Opts {
                    texture: flag("--texture").map(std::path::Path::new),
                    direction: flag("--direction").map(std::path::Path::new),
                    tile: num("--tile", 512.0),
                    only: flag("--only").map(String::as_str),
                    look,
                    preview: args.iter().any(|a| a == "--preview"),
                },
            )
        }
        Some("hero-detail") => {
            let (Some(beauty), Some(out)) = (args.get(1), args.get(2)) else {
                return Err(ForgeError::Usage(
                    "asset-forge hero-detail <beauty.png> <out.png> [--depth depth.png] [--denoise 0.25] [--seed N] [--prompt TEXT]".into(),
                ));
            };
            let mut depth = None;
            let mut denoise = 0.25_f32;
            let mut seed = 71_003_u64;
            let mut prompt = hero::texture::DETAIL_PROMPT.to_owned();
            let mut it = args.iter().skip(3);
            while let Some(a) = it.next() {
                match (a.as_str(), it.next()) {
                    ("--depth", Some(v)) => depth = Some(std::path::PathBuf::from(v)),
                    ("--denoise", Some(v)) => denoise = v.parse().unwrap_or(denoise),
                    ("--seed", Some(v)) => seed = v.parse().unwrap_or(seed),
                    ("--prompt", Some(v)) => prompt.clone_from(v),
                    (other, _) => return Err(ForgeError::Usage(format!("unknown hero-detail flag {other}"))),
                }
            }
            let p = hero::texture::detail_pass(
                &paths,
                std::path::Path::new(beauty),
                depth.as_deref(),
                &prompt,
                denoise,
                seed,
                std::path::Path::new(out),
            )?;
            println!("wrote {}", p.display());
            Ok(())
        }
        Some("hero-versus") => {
            let (Some(board), Some(after)) = (args.get(1), args.get(2)) else {
                return Err(ForgeError::Usage("asset-forge hero-versus <board.png> <after.png> [out.png]".into()));
            };
            let out = args.get(3).map_or_else(
                || paths.root.join("docs/handover-shots/asset-pipeline-v2-vs-penpot.png"),
                std::path::PathBuf::from,
            );
            hero::demo::versus(std::path::Path::new(board), std::path::Path::new(after), &out).map(|p| println!("wrote {}", p.display()))
        }
        Some("scrim-plate") => {
            let (Some(masters), Some(direction), Some(out)) = (args.get(1), args.get(2), args.get(3)) else {
                return Err(ForgeError::Usage(
                    "asset-forge scrim-plate <plate v2 masters dir> <fibre direction map.png> <out dir>".into(),
                ));
            };
            let [masters, direction, out] = [masters, direction, out].map(std::path::Path::new);
            scrim_plate::build(masters, direction, out).map(|_| ())
        }
        Some("sheet") => {
            let mut ledger = ledger::Ledger::load(&paths.assets())?;
            ledger.save()?;
            sheet::write(&paths, &ledger)
        }
        _ => Err(ForgeError::Usage(
            "asset-forge [--lane local|cloud] [--masters <snake_name>] [--sketch <folder>] doctor | build [--set glass|fluid|scifi|classic|adas|logos|fonts|comfy|<cluster set>] [--force] [--only <job>] | sheet | scrim-plate <masters> <direction map> <out> | selftest | prebuild --list|<snake_name>...|--all [--preview] | texture <name> <out_dir> [size] [seed] | texture --list | tile-vet <png>... | gate <png or folder>... [--level normal|print|live] [--rim <cx,cy,inner,outer>] | hero-demo [--preview] | hero-smoke [--cpu-ok] | hero-proof <name> <out_dir> | hero-scene <scene.json> <out_dir> [--check] [--set <path>=<value>]... [--try <name> ...]... | hero-scrim <out_dir> [--texture <png>] [--direction <png>] [--tile <px>] [--only <scene>] [--sky <share>] [--fibre-rough|--fibre-dark|--fibre-light|--frost-fibre-rough|--frost-fibre-light <v>] [--preview] | hero-versus <board.png> <after.png> [out.png] | cloud setup|up|down|status|spend|doctor".into(),
        )),
    }
}

/// Describes the current recipes without starting any rendering tools.
fn texture_catalog_lines() -> Vec<String> {
    use hero::{carbon, texture as tex};
    let mut lines = Vec::new();
    lines.extend(tex::COOKBOOK.iter().map(|r| {
        format!(
            "{} (seamless texture) seed={} prompt=\"{}\" negative=\"{}, {}\"",
            r.name,
            r.seed,
            r.prompt,
            tex::NEGATIVE,
            r.negative
        )
    }));
    lines.extend(tex::PLATES.iter().map(|r| {
        format!(
            "{} (environment panorama 2:1) seed={} prompt=\"{}\" negative=\"{}\"",
            r.name, r.seed, r.prompt, r.negative
        )
    }));
    lines.push(format!(
        "{} (procedural forged carbon) seed={}",
        carbon::NAME,
        carbon::SEED
    ));
    lines
}

/// `texture <name> <out_dir> [size] [seed]`: one texture of the cookbook, one environment, or the
/// computed forged carbon of `seed`, 4096 px wide unless `size` says otherwise.
/// `texture --list` prints the recipe catalogue without rendering anything.
fn texture(paths: &paths::Paths, args: &[String]) -> Result<()> {
    use hero::{carbon, texture as tex};
    if args.len() == 1 && args[0] == "--list" {
        for line in texture_catalog_lines() {
            println!("{line}");
        }
        return Ok(());
    }
    let (Some(name), Some(dir)) = (args.first(), args.get(1).map(Path::new)) else {
        return Err(ForgeError::Usage(
            "asset-forge texture <name> <out_dir> [size] [seed] | texture --list".into(),
        ));
    };
    let size = match args.get(2).map(|s| s.parse::<usize>()) {
        None => 4096,
        Some(Ok(px)) if (256..=8192).contains(&px) => px,
        Some(_) => return Err(ForgeError::Usage("the size is a number of px from 256 to 8192".into())),
    };
    let made = match (tex::recipe(name), tex::plate(name)) {
        (Some(r), _) => vec![tex::make_texture(paths, &r, size, dir)?],
        (None, Some(r)) => vec![tex::make_panorama(paths, &r, size, dir)?],
        (None, None) if name == carbon::NAME => {
            let seed = args.get(3).map_or(Ok(carbon::SEED), |s| s.parse());
            let seed = seed.map_err(|_| ForgeError::Usage("the seed is a whole number".into()))?;
            carbon::sheet(dir, size, seed)?
        }
        (None, None) => {
            let known: Vec<&str> = tex::COOKBOOK.iter().chain(tex::PLATES).map(|r| r.name).collect();
            return Err(ForgeError::Usage(format!(
                "no texture named {name}; there are {}, {}",
                known.join(", "),
                carbon::NAME
            )));
        }
    };
    for path in made {
        println!("wrote {}", path.display());
    }
    Ok(())
}

/// `tile-vet <png>...`: the test every ComfyUI tile gets, on files that already exist. A picture
/// twice as wide as it is high counts as a panorama.
fn tile_vet(files: &[String]) -> Result<()> {
    use hero::tile::{vet, Wrap};
    if files.is_empty() {
        return Err(ForgeError::Usage("asset-forge tile-vet <png>...".into()));
    }
    let mut refused = 0;
    for f in files {
        let t = img::load(Path::new(f))?;
        let report = vet(&t, if t.w == 2 * t.h { Wrap::Panorama } else { Wrap::Tile });
        let faults = report.faults();
        println!(
            "{} {f}: {report}",
            if faults.is_empty() { "sound  " } else { "REFUSED" }
        );
        for fault in &faults {
            println!("        {fault}");
        }
        refused += usize::from(!faults.is_empty());
    }
    if refused > 0 {
        return Err(error::tool_err(
            "tile-vet",
            format!("{refused} of {} refused", files.len()),
        ));
    }
    Ok(())
}

/// Checks Blender, ComfyUI, the models and the GPU; fails when a required piece is missing.
fn doctor(paths: &paths::Paths) -> Result<()> {
    let mut ok = true;
    let mut check = |name: &str, pass: bool, detail: String| {
        println!("{} {name}: {detail}", if pass { "✓" } else { "✗" });
        ok &= pass;
    };
    check(
        "repo root",
        paths.root.join("assets").is_dir(),
        paths.root.display().to_string(),
    );
    match blender::version(&paths.blender) {
        Ok(v) => check(
            "blender",
            v.starts_with("Blender 5."),
            format!("{v} ({})", paths.blender.display()),
        ),
        Err(e) => check("blender", false, e.to_string()),
    }
    let py = paths.comfy_dir.join("python_embeded").join("python.exe");
    check("comfyui install", py.is_file(), paths.comfy_dir.display().to_string());
    let models = paths.comfy_models();
    let ckpt = models.join("checkpoints").join(paths::SDXL_CKPT);
    let size = std::fs::metadata(&ckpt).map(|m| m.len()).unwrap_or(0);
    check(
        "sdxl base 1.0",
        size == paths::SDXL_BYTES,
        format!("{} ({size} bytes)", ckpt.display()),
    );
    let up = models.join("upscale_models").join(paths::UPSCALER);
    let size = std::fs::metadata(&up).map(|m| m.len()).unwrap_or(0);
    check(
        "4x-UltraSharp",
        size == paths::UPSCALER_BYTES,
        format!("{} ({size} bytes)", up.display()),
    );
    match comfy::Comfy::connect(paths) {
        Ok(c) => {
            let stats = c.stats().unwrap_or_default();
            let dev = stats["devices"][0]["name"].as_str().unwrap_or("?").to_owned();
            let vram = stats["devices"][0]["vram_total"].as_u64().unwrap_or(0) / 1_048_576;
            check(
                "comfyui api",
                true,
                format!("{} up; {dev}, {vram} MB VRAM", paths.comfy_url),
            );
            // Optional models (asset pipeline v2): reported, never required.
            let m = hero::texture::Models::probe(&c);
            let show = |o: &Option<String>| o.clone().unwrap_or_else(|| "not installed (optional)".into());
            println!("· sdxl refiner: {}", show(&m.refiner));
            println!("· controlnet depth: {}", show(&m.depth));
            println!("· controlnet canny: {}", show(&m.canny));
        }
        Err(e) => check("comfyui api", false, e.to_string()),
    }
    let wf = paths.forge_dir().join("workflows").join("sdxl_plate.json");
    check("workflow sdxl_plate.json", wf.is_file(), wf.display().to_string());
    if ok {
        println!("doctor: all checks passed");
        Ok(())
    } else {
        Err(error::tool_err("doctor", "one or more checks failed"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The code re-cut registered a set for every dash, so a dash thread never edits the three
    /// lists: each module directory of `fh6-clusters` has its set here, and every set has its arm in
    /// `sets::build`.
    #[test]
    fn every_dash_module_has_a_set() {
        let clusters = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../crates/fh6-clusters/src/clusters");
        let mut seen = 0;
        for dir in std::fs::read_dir(&clusters).expect("the clusters folder").flatten() {
            if !dir.path().is_dir() {
                continue;
            }
            let name = dir.file_name().to_string_lossy().into_owned();
            assert!(SETS.contains(&name.as_str()), "{name} has no asset-forge set");
            seen += 1;
        }
        assert_eq!(seen, 74);
        // `sets::build` ignores an unknown name, so a set without its arm would build nothing.
        let arms = include_str!("sets/mod.rs");
        for set in SETS {
            assert!(
                arms.contains(&format!("\"{set}\" =>")),
                "{set} has no arm in sets::build"
            );
        }
    }

    fn args(list: &[&str]) -> Vec<String> {
        list.iter().map(|a| (*a).to_owned()).collect()
    }

    fn parse(list: &[&str]) -> (Result<Vec<String>>, paths::Paths) {
        let mut paths = paths::Paths::discover();
        let rest = globals_from(&mut paths, &args(list), None, None);
        (rest, paths)
    }

    #[test]
    fn texture_catalog_lists_every_recipe_without_a_gpu() {
        use hero::{carbon, texture as tex};
        let lines = texture_catalog_lines();
        assert_eq!(lines.len(), tex::COOKBOOK.len() + tex::PLATES.len() + 1);
        for r in tex::COOKBOOK.iter().chain(tex::PLATES) {
            assert!(lines.iter().any(|line| {
                line.starts_with(&format!("{} (", r.name)) && line.contains(&format!("seed={}", r.seed))
            }));
        }
        assert!(lines.iter().any(|line| {
            line.starts_with(&format!("{} (", carbon::NAME)) && line.contains(&format!("seed={}", carbon::SEED))
        }));
        let (rest, paths) = parse(&["texture", "--list", "--sketch", "looks"]);
        dispatch(&paths, &rest.unwrap()).unwrap();
    }

    #[test]
    fn the_lane_flag_is_taken_out_wherever_it_stands() {
        let (rest, paths) = parse(&["build", "--lane", "cloud", "--set", "glass"]);
        assert_eq!(rest.unwrap(), args(&["build", "--set", "glass"]));
        assert_eq!(paths.lane, lane::Lane::Cloud);

        let (rest, paths) = parse(&["--lane", "local", "doctor"]);
        assert_eq!(rest.unwrap(), args(&["doctor"]));
        assert_eq!(paths.lane, lane::Lane::Local);

        // Without the flag, the environment decides, and the flag wins over it.
        let mut paths = paths::Paths::discover();
        globals_from(&mut paths, &args(&["doctor"]), Some("cloud".into()), None).unwrap();
        assert_eq!(paths.lane, lane::Lane::Cloud);
        let mut paths = paths::Paths::discover();
        globals_from(
            &mut paths,
            &args(&["--lane", "local", "doctor"]),
            Some("cloud".into()),
            None,
        )
        .unwrap();
        assert_eq!(paths.lane, lane::Lane::Local);
    }

    #[test]
    fn a_run_that_only_sketches_starts_neither_blender_nor_comfyui() {
        let (rest, paths) = parse(&["build", "--sketch", "looks", "--set", "glass"]);
        assert_eq!(rest.unwrap(), args(&["build", "--set", "glass"]));
        assert_eq!(paths.sketch.as_deref(), Some(Path::new("looks")));
        assert!(paths.may_start("Blender").is_err());
        assert!(comfy::Comfy::connect(&paths).is_err());
        assert!(blender::run(&paths, "nothing", "", &serde_json::json!({})).is_err());
        assert!(parse(&["doctor"]).1.may_start("Blender").is_ok());
        assert!(parse(&["doctor", "--sketch"]).0.is_err());
        // The half-size flag of the demo, the scrim and the prebuild is another one, and theirs.
        let (rest, paths) = parse(&["hero-demo", "--preview"]);
        assert_eq!((rest.unwrap(), paths.sketch), (args(&["hero-demo", "--preview"]), None));
    }

    #[test]
    fn a_wrong_or_missing_lane_or_masters_name_is_refused() {
        assert!(parse(&["--lane", "moon", "doctor"]).0.is_err());
        assert!(parse(&["doctor", "--lane"]).0.is_err());
        assert!(parse(&["doctor", "--masters"]).0.is_err());
        assert!(parse(&["--masters", "Not A Dash", "doctor"]).0.is_err());
    }
}
