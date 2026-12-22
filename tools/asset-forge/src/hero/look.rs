//! `asset-forge hero-scene`: tries lights, finishes and edges on a scene that has been rendered
//! before, with no cargo build between two trials.
//!
//! Every hero render leaves its scene in `target/asset-forge/blender/hero_<scene>.json`, with the
//! script that drew it beside it (`hero_<scene>.py`). This command changes numbers in the scene, in
//! the recipe's own units, draws it with that same script, and prints what [`gate`] reads on the
//! finished key. What you settle on goes back into the recipe: a plate that ships is always the
//! recipe's own render.
//!
//! ```text
//! asset-forge hero-scene <scene.json> <out_dir> --check --set rigs.key.power=0.8
//! gpu-lock run --lane local --minutes 5 ... -- asset-forge hero-scene <scene.json> <out_dir>
//!     --scale 0.5 --samples 64 --set rigs.sky.power=0.2
//!     --try satin --set materials.lip.rough=0.3
//!     --try bright --set materials.lip.rough=0.15 --set rigs.key.az=-120
//! ```
use crate::error::{io_err, tool_err, ForgeError, Result};
use crate::hero::frame::PX;
use crate::hero::gate::{self, Level};
use crate::hero::ship;
use crate::hero::{bpy, convert_passes, plate_stats};
use crate::img::{self, Img};
use crate::lane::{Lane, Lock};
use crate::paths::Paths;
use serde_json::{json, Value};
use std::path::{Path, PathBuf};
use std::time::Instant;

const USAGE: &str = "asset-forge hero-scene <scene.json> <out_dir> [--check] [--set <path>=<value>]... [--only <part>,<part>] [--samples <n>] [--scale <s>] [--crop <x>,<y>,<w>,<h>] [--level normal|recreation|live] [--try <name> [--set <path>=<value>]...]...
  rigs.<light>.power|az|el|dist|size|color   rigs.hdri|hdri_rot|exposure
  materials.<name>.<setting>                 parts.<name>.at|z|rot|bevel|thick
  passes.swing=false                         (a name may end in *; px, degrees and power as in the recipe)";

/// One `--set <path>=<value>`.
#[derive(Debug, Clone, PartialEq)]
struct Change {
    path: String,
    value: Value,
}

impl Change {
    /// Parses `rigs.key.power=0.8`. A value that is not JSON is taken as text (`finish=bead`).
    fn parse(text: &str) -> Result<Self> {
        let (path, value) = text
            .split_once('=')
            .ok_or_else(|| ForgeError::Usage(format!("--set {text}: write it as <path>=<value>")))?;
        Ok(Self {
            path: path.trim().to_owned(),
            value: serde_json::from_str(value).unwrap_or_else(|_| json!(value)),
        })
    }
}

/// One picture: its folder's name (`None`: the output folder itself) and its changes.
#[derive(Debug, Clone, Default, PartialEq)]
struct Trial {
    name: Option<String>,
    changes: Vec<Change>,
}

/// The parsed command line.
#[derive(Debug, Clone, Default, PartialEq)]
struct Job {
    scene: PathBuf,
    out: PathBuf,
    trials: Vec<Trial>,
    only: Vec<String>,
    samples: Option<u32>,
    scale: Option<f64>,
    crop: Option<[f64; 4]>,
    level: Level,
    check: bool,
}

impl Job {
    /// Reads the arguments after `hero-scene`. A `--set` before the first `--try` counts for every
    /// trial; one after it only for that trial.
    fn parse(args: &[String]) -> Result<Self> {
        let usage = || ForgeError::Usage(USAGE.into());
        let (Some(scene), Some(out)) = (args.first(), args.get(1)) else {
            return Err(usage());
        };
        if scene.starts_with("--") || out.starts_with("--") {
            return Err(usage());
        }
        let mut job = Self {
            scene: scene.into(),
            out: out.into(),
            ..Self::default()
        };
        let mut shared = Vec::new();
        let mut it = args.iter().skip(2);
        while let Some(flag) = it.next() {
            if flag == "--check" {
                job.check = true;
                continue;
            }
            let value = it
                .next()
                .ok_or_else(|| ForgeError::Usage(format!("{flag} needs a value\n{USAGE}")))?;
            let bad = || ForgeError::Usage(format!("{flag} {value}: not a number it can use"));
            match flag.as_str() {
                "--set" => {
                    let change = Change::parse(value)?;
                    job.trials
                        .last_mut()
                        .map_or(&mut shared, |t| &mut t.changes)
                        .push(change);
                }
                "--try" => {
                    if !crate::lane::valid_masters_name(value)
                        || job.trials.iter().any(|t| t.name.as_ref() == Some(value))
                    {
                        return Err(ForgeError::Usage(format!(
                            "--try {value}: give each trial a name of its own, in a-z, 0-9 and _"
                        )));
                    }
                    job.trials.push(Trial {
                        name: Some(value.clone()),
                        changes: shared.clone(),
                    });
                }
                "--only" => job.only = value.split(',').map(|n| n.trim().to_owned()).collect(),
                "--samples" => job.samples = Some(value.parse().ok().filter(|n| *n > 0).ok_or_else(bad)?),
                "--scale" => job.scale = Some(value.parse().ok().filter(|s| *s > 0.0 && *s <= 8.0).ok_or_else(bad)?),
                "--crop" => {
                    let n: Vec<f64> = value.split(',').filter_map(|v| v.trim().parse().ok()).collect();
                    job.crop = Some(
                        <[f64; 4]>::try_from(n)
                            .ok()
                            .filter(|c| c[2] >= 1.0 && c[3] >= 1.0)
                            .ok_or_else(bad)?,
                    );
                }
                "--level" => job.level = Level::parse(value)?,
                _ => return Err(ForgeError::Usage(format!("unknown hero-scene flag {flag}\n{USAGE}"))),
            }
        }
        if job.trials.is_empty() {
            job.trials.push(Trial {
                name: None,
                changes: shared,
            });
        }
        Ok(job)
    }

    /// Where a trial's files go.
    fn dir(&self, trial: &Trial) -> PathBuf {
        trial
            .name
            .as_ref()
            .map_or_else(|| self.out.clone(), |n| self.out.join(n))
    }

    /// The scene of one trial, with a line for every number that changed.
    fn scene(&self, scene: &Value, script: &str, trial: &Trial) -> Result<(Value, Vec<String>)> {
        let mut v = scene.clone();
        // The data passes cost time and tell nothing about the look; `--set passes.data=true`
        // brings one back.
        for pass in ["data", "ao", "rmh", "emission"] {
            v["passes"][pass] = json!(false);
        }
        let mut said = Vec::new();
        for c in &trial.changes {
            said.extend(apply(&mut v, c, script)?);
        }
        if !self.only.is_empty() {
            keep(&mut v, &self.only)?;
        }
        if let Some(n) = self.samples {
            v["samples"] = json!(n);
        }
        if let Some(c) = self.crop {
            crop(&mut v, c)?;
        }
        if let Some(s) = self.scale {
            rescale(&mut v, s);
        }
        v["out"] = json!(self.dir(trial).to_string_lossy());
        Ok((v, said))
    }
}

/// Runs the command. Every trial is worked out before the first one is drawn, so a slip in the
/// last one costs no GPU time; `--check` stops there.
pub fn cli(paths: &Paths, args: &[String]) -> Result<()> {
    let mut job = Job::parse(args)?;
    // Blender takes a relative path from its own folder.
    job.out = std::path::absolute(&job.out).map_err(|e| io_err(&job.out, e))?;
    let text = std::fs::read_to_string(&job.scene).map_err(|e| io_err(&job.scene, e))?;
    let scene: Value = serde_json::from_str(&text).map_err(|source| ForgeError::Json {
        context: job.scene.display().to_string(),
        source,
    })?;
    for key in ["rigs", "materials", "parts"] {
        if !scene[key].is_array() {
            return Err(tool_err(
                "hero-scene",
                format!(
                    "{} has no {key}: it needs the scene of a hero render, target/asset-forge/blender/hero_<scene>.json",
                    job.scene.display()
                ),
            ));
        }
    }
    let own = crate::blender::source(bpy::HERO);
    let beside = job.scene.with_extension("py");
    let script = std::fs::read_to_string(&beside).unwrap_or_else(|_| own.clone());
    println!(
        "hero-scene: asset-forge {}, Blender script {} ({})",
        option_env!("GITHUB_SHA").map_or("local build", |sha| sha.get(..8).unwrap_or(sha)),
        crate::ledger::fingerprint(&[script.as_bytes()]),
        if script == own {
            "the same as this program's own"
        } else {
            "the one the scene was last drawn with"
        }
    );

    let stem = job
        .scene
        .file_stem()
        .map_or_else(|| "scene".into(), |s| s.to_string_lossy());
    let name = format!("look_{stem}");
    let mut plan = Vec::with_capacity(job.trials.len());
    for trial in &job.trials {
        let dir = job.dir(trial);
        // `Scene::render` trusts a folder whose stamp matches, and a masters folder has no stamp.
        let ours = dir.join("blender").join(format!("{name}.json")).is_file();
        if dir.join(".fp").exists() || (!ours && dir.join("beauty_0.png").exists()) {
            return Err(tool_err(
                "hero-scene",
                format!(
                    "{} holds a recipe's render: give the look a folder of its own",
                    dir.display()
                ),
            ));
        }
        let (v, said) = job.scene(&scene, &script, trial)?;
        println!("{}:", trial.name.as_deref().unwrap_or("look"));
        for line in said {
            println!("  {line}");
        }
        plan.push((dir, v));
    }
    if job.check {
        println!(
            "hero-scene: {} trial(s) are ready to draw (--check draws nothing)",
            plan.len()
        );
        return Ok(());
    }

    let lock = Lock::require(&paths.tools, Lane::Local)?;
    println!("GPU lane: held by {} for {}", lock.thread, lock.job);
    let mut rest = Vec::with_capacity(plan.len());
    for (dir, v) in &plan {
        rest.extend(draw(paths, &name, &script, dir, v, job.level)?);
    }
    if plan.len() > 1 {
        let sheet = job.out.join("look.png");
        img::save_png(&ship::one_to_one(rest.iter()), &sheet, false, true)?;
        println!(
            "hero-scene: the rest key of every trial, in the order above: {}",
            sheet.display()
        );
    }
    println!("Settled? Put the numbers into the recipe, build once, and render the plate there.");
    Ok(())
}

/// Draws one trial, prints the gate's reading of each key and returns the finished rest key.
fn draw(paths: &Paths, name: &str, script: &str, dir: &Path, scene: &Value, level: Level) -> Result<Option<Img>> {
    std::fs::create_dir_all(dir).map_err(|e| io_err(dir, e))?;
    // The scene, script and log of a look stay with its pictures, and never reach the masters.
    let look = Paths {
        scratch: dir.to_path_buf(),
        masters: None,
        lane: Lane::Local,
        ..paths.clone()
    };
    for old in ship::keys_in(dir) {
        std::fs::remove_file(&old).map_err(|e| io_err(&old, e))?;
    }
    let t0 = Instant::now();
    crate::blender::run_source(&look, name, script, scene)?;
    convert_passes(dir)?;
    println!("{}: {:.0} s", dir.display(), t0.elapsed().as_secs_f32());

    let density = density(scene);
    let factor = density.round().max(1.0) as usize;
    if (density - factor as f64).abs() > 1e-3 {
        println!("  drawn at {density:.2} px per 4K px: thin highlights read lower than on the plate itself");
    }
    let mut keys = Vec::new();
    for (i, path) in ship::keys_in(dir).iter().enumerate() {
        let raw = img::load(path)?;
        if let Some(why) = plate_stats(&raw).fault() {
            return Err(tool_err("hero-scene", format!("{}: {why}", path.display())));
        }
        let im = ship::finish(&raw, factor, ship::roll_off(level), i as u32);
        let report = gate::check(&im, level);
        let faults = report.faults();
        println!("  key {i}: {} {report}", if faults.is_empty() { "ok" } else { "NO" });
        for line in faults {
            println!("     no: {line}");
        }
        for line in report.notes() {
            println!("     look: {line}");
        }
        keys.push(im);
    }
    img::save_png(&ship::one_to_one(keys.iter()), &dir.join("look.png"), false, true)?;
    println!("  finished at 1:1: {}", dir.join("look.png").display());
    Ok(keys.into_iter().next())
}

/// Applies one change and says what it did, one line per light, material or part.
fn apply(scene: &mut Value, change: &Change, script: &str) -> Result<Vec<String>> {
    let Change { path, value } = change;
    let refuse = |why: String| ForgeError::Usage(format!("--set {path}: {why}"));
    let (head, rest) = path.split_once('.').ok_or_else(|| refuse(USAGE.into()))?;
    let (name, key) = rest.rsplit_once('.').unwrap_or(("", rest));
    let mut said = Vec::new();
    let mut say = |who: &str, old: &Value| said.push(format!("{who}.{key}: {} -> {}", short(old), short(value)));
    match (head, name) {
        ("rigs", "") => {
            let old = turn_with(scene, |rig| set_rig(rig, key, value))
                .ok_or_else(|| refuse("a rig has hdri, hdri_rot and exposure (numbers)".into()))?;
            say("rigs", &old);
        }
        ("rigs", _) => {
            let names = names(&scene["rigs"][0]["lights"]);
            let mut fault = None;
            turn_with(scene, |rig| {
                for light in rig["lights"].as_array_mut()?.iter_mut().filter(|l| matches(name, l)) {
                    match set_light(light, key, value) {
                        Ok(old) => say(&format!("rigs.{}", light["name"].as_str().unwrap_or("?")), &old),
                        Err(why) => fault = Some(why),
                    }
                }
                Some(Value::Null)
            });
            if let Some(why) = fault {
                return Err(refuse(why));
            }
            if said.is_empty() {
                return Err(refuse(format!("no light {name}; there are {names}")));
            }
        }
        ("materials", n) if !n.is_empty() => {
            if !script.contains(&format!("'{key}'")) {
                return Err(refuse(format!("the Blender script reads no setting called {key}")));
            }
            for m in scene["materials"].as_array_mut().into_iter().flatten() {
                if matches(name, m) {
                    say(&format!("materials.{}", m["name"].as_str().unwrap_or("?")), &m[key]);
                    m[key] = value.clone();
                }
            }
            if said.is_empty() {
                let names = names(&scene["materials"]);
                return Err(refuse(format!("no material {name}; there are {names}")));
            }
        }
        ("parts", n) if !n.is_empty() => {
            for p in scene["parts"].as_array_mut().into_iter().flatten() {
                if matches(name, p) {
                    let old = set_part(p, key, value).map_err(&refuse)?;
                    say(&format!("parts.{}", p["name"].as_str().unwrap_or("?")), &old);
                }
            }
            if said.is_empty() {
                let names = names(&scene["parts"]);
                return Err(refuse(format!("no part {name}; there are {names}")));
            }
        }
        ("passes", "") if value.is_boolean() && scene["passes"][key].is_boolean() => {
            say("passes", &scene["passes"][key]);
            scene["passes"][key] = value.clone();
        }
        _ => return Err(refuse(format!("not something a trial can change\n{USAGE}"))),
    }
    Ok(said)
}

/// Whether `pattern` names this light, material or part; a trailing `*` matches any ending.
fn matches(pattern: &str, item: &Value) -> bool {
    let name = item["name"].as_str().unwrap_or("");
    pattern
        .strip_suffix('*')
        .map_or(name == pattern, |start| name.starts_with(start))
}

/// The names in a list, for an error message.
fn names(list: &Value) -> String {
    let mut out: Vec<&str> = list
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|i| i["name"].as_str())
        .collect();
    out.dedup();
    out.join(", ")
}

/// A value as it is typed in a recipe: four decimals at most.
fn short(v: &Value) -> String {
    match v {
        Value::Null => "not set".to_owned(),
        Value::Number(n) => format!("{}", (n.as_f64().unwrap_or(0.0) * 1e4).round() / 1e4),
        Value::Array(a) if a.len() <= 4 => format!("[{}]", a.iter().map(short).collect::<Vec<_>>().join(", ")),
        Value::Array(a) => format!("{} values", a.len()),
        other => other.to_string(),
    }
}

/// Changes the rest rig with `f` and turns the other rigs from it again, as `Scene::rigs` does: the
/// whole rig swings until its first light stands at that key's azimuth.
fn turn_with(scene: &mut Value, mut f: impl FnMut(&mut Value) -> Option<Value>) -> Option<Value> {
    let rigs = scene["rigs"].as_array_mut()?;
    let (rest, swing) = rigs.split_first_mut()?;
    let first = |rig: &Value| Polar::read(&rig["lights"][0]).map_or(0.0, |p| p.az);
    let (az, sky) = (first(rest), num(&rest["hdri_rot"]));
    let old = f(rest)?;
    let moved = first(rest) - az;
    for rig in swing {
        let turn = (num(&rig["hdri_rot"]) - sky).to_degrees() - moved;
        let mut v = rest.clone();
        v["hdri_rot"] = json!(num(&rest["hdri_rot"]) + turn.to_radians());
        for light in v["lights"].as_array_mut()? {
            let (sin, cos) = turn.to_radians().sin_cos();
            let [x, y, z] = offset(light);
            place(light, [x * cos + y * sin, y * cos - x * sin, z]);
        }
        *rig = v;
    }
    Some(old)
}

/// Sets a rig's own number and returns the old one (the turn in degrees, as in the recipe).
fn set_rig(rig: &mut Value, key: &str, value: &Value) -> Option<Value> {
    let v = value.as_f64()?;
    let old = num(rig.get(key)?);
    let (old, new) = match key {
        "hdri" | "exposure" => (old, v),
        "hdri_rot" => (old.to_degrees(), v.to_radians()),
        _ => return None,
    };
    rig[key] = json!(new);
    Some(json!(old))
}

/// A light as the recipe writes it: degrees, local px and calibrated power.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Polar {
    az: f64,
    el: f64,
    dist: f64,
    power: f64,
}

impl Polar {
    /// Reads it back from where the light stands ([`super::rig::Light::place`], the other way).
    fn read(light: &Value) -> Option<Self> {
        let [x, y, z] = offset(light);
        let d = (x * x + y * y + z * z).sqrt();
        (d > 0.0).then(|| Self {
            az: (-y).atan2(x).to_degrees(),
            el: (z / d).clamp(-1.0, 1.0).asin().to_degrees(),
            dist: d / f64::from(PX),
            power: num(&light["energy"]) / (10.0 * d * d),
        })
    }

    /// Puts the light there.
    fn write(self, light: &mut Value) {
        let (a, e, d) = (self.az.to_radians(), self.el.to_radians(), self.dist * f64::from(PX));
        place(light, [a.cos() * e.cos() * d, -a.sin() * e.cos() * d, e.sin() * d]);
        light["energy"] = json!(self.power * 10.0 * d * d);
    }
}

/// Changes one setting of a light and returns the old value, or says why it cannot.
fn set_light(light: &mut Value, key: &str, value: &Value) -> std::result::Result<Value, String> {
    let px = f64::from(PX);
    match key {
        "color" => {
            let rgb = floats::<3>(value).ok_or("color takes [r,g,b]")?;
            Ok(std::mem::replace(&mut light["color"], json!(rgb)))
        }
        "size" => {
            let [w, h] = value
                .as_f64()
                .map(|s| [s, s])
                .or_else(|| floats::<2>(value))
                .ok_or("size takes one number or [w,h]")?;
            let old = floats::<2>(&light["size"]).ok_or("the light has no size")?;
            light["size"] = json!([w * px, h * px]);
            Ok(json!([old[0] / px, old[1] / px]))
        }
        "power" | "az" | "el" | "dist" => {
            let v = value.as_f64().ok_or_else(|| format!("{key} takes a number"))?;
            let mut p = Polar::read(light).ok_or("the light stands on its own target")?;
            if p.el > 89.9 && matches!(key, "az" | "el") {
                return Err("the light hangs straight overhead, so its azimuth is lost: move it in the recipe".into());
            }
            let field = match key {
                "az" => &mut p.az,
                "el" => &mut p.el,
                "dist" => &mut p.dist,
                _ => &mut p.power,
            };
            let old = std::mem::replace(field, v);
            p.write(light);
            Ok(json!(old))
        }
        _ => Err("a light has power, az, el, dist, size and color".into()),
    }
}

/// Changes one setting of a part, in local px and degrees, and returns the old value.
fn set_part(part: &mut Value, key: &str, value: &Value) -> std::result::Result<Value, String> {
    let px = f64::from(PX);
    let kind = part["type"].as_str().unwrap_or("part").to_owned();
    let number = || value.as_f64().ok_or_else(|| format!("{key} takes a number"));
    match key {
        "at" => {
            let [x, y] = floats::<2>(value).ok_or("at takes [x,y]")?;
            let old = floats::<3>(&part["loc"]).ok_or("the part has no place")?;
            part["loc"] = json!([x * px, -y * px, old[2]]);
            Ok(json!([old[0] / px, -old[1] / px]))
        }
        "z" => {
            let new = number()? * px;
            let old = std::mem::replace(&mut part["loc"][2], json!(new));
            Ok(json!(num(&old) / px))
        }
        "rot" => {
            let new = -number()?.to_radians();
            let old = std::mem::replace(&mut part["rot"], json!(new));
            Ok(json!(-num(&old).to_degrees()))
        }
        "bevel" | "thick" if part[key].is_number() => {
            let new = number()? * px;
            let old = std::mem::replace(&mut part[key], json!(new));
            Ok(json!(num(&old) / px))
        }
        _ => Err(format!(
            "a {kind} has no {key} to change here (at, z and rot, and bevel and thick on an extrusion); its shape is in the recipe, so that takes a build"
        )),
    }
}

/// Keeps only the parts that `only` names.
fn keep(scene: &mut Value, only: &[String]) -> Result<()> {
    let all = names(&scene["parts"]);
    for pattern in only {
        if !scene["parts"]
            .as_array()
            .into_iter()
            .flatten()
            .any(|p| matches(pattern, p))
        {
            return Err(ForgeError::Usage(format!("--only {pattern}: there are {all}")));
        }
    }
    if let Some(parts) = scene["parts"].as_array_mut() {
        parts.retain(|p| only.iter().any(|pattern| matches(pattern, p)));
    }
    Ok(())
}

/// Output px per local 4K px.
fn density(scene: &Value) -> f64 {
    let f = &scene["frame"];
    let width = if f["type"] == "ORTHO" {
        num(&f["ortho_scale"])
    } else {
        // `Frame::to_json`: the distance at which a 36 mm sensor sees the frame's width.
        num(&f["distance"]) * 36.0 / num(&f["lens"]).max(1.0)
    };
    num(&f["res"][0]) * f64::from(PX) / width.max(1e-6)
}

/// Points the camera at `x, y, w, h` in local px, at the density it had.
fn crop(scene: &mut Value, [x, y, w, h]: [f64; 4]) -> Result<()> {
    if scene["frame"]["type"] != "ORTHO" {
        return Err(ForgeError::Usage(
            "--crop works on a straight-down (ortho) frame".into(),
        ));
    }
    let (k, px) = (density(scene), f64::from(PX));
    let res = [(w * k).round().max(1.0), (h * k).round().max(1.0)];
    // A tilted frame shows a point of z = 0 at y cos(tilt), so its aim lies further out.
    let squash = scene["frame"]["ortho_tilt"]
        .as_f64()
        .map_or(1.0, |t| t.to_radians().cos().max(1e-3));
    scene["frame"]["centre"] = json!([(x + w * 0.5) * px, -(y + h * 0.5) / squash * px]);
    scene["frame"]["res"] = json!([res[0] as u32, res[1] as u32]);
    scene["frame"]["ortho_scale"] = json!(res[0] / k * px);
    Ok(())
}

/// Draws the same view with `s` times the pixels.
fn rescale(scene: &mut Value, s: f64) {
    let k = density(scene) * s;
    let res = [0, 1].map(|i| (num(&scene["frame"]["res"][i]) * s).round().max(1.0));
    scene["frame"]["res"] = json!([res[0] as u32, res[1] as u32]);
    if scene["frame"]["type"] == "ORTHO" {
        // The rounded width decides, so the picture keeps its scale to the px.
        scene["frame"]["ortho_scale"] = json!(res[0] / k * f64::from(PX));
    }
}

/// A light's place relative to its target, in Blender units.
fn offset(light: &Value) -> [f64; 3] {
    [0, 1, 2].map(|i| num(&light["loc"][i]) - num(&light["target"][i]))
}

/// Puts a light at `p` from its target.
fn place(light: &mut Value, p: [f64; 3]) {
    let loc = [0, 1, 2].map(|i| num(&light["target"][i]) + p[i]);
    light["loc"] = json!(loc);
}

/// A number, or 0 where there is none.
fn num(v: &Value) -> f64 {
    v.as_f64().unwrap_or(0.0)
}

/// `N` numbers.
fn floats<const N: usize>(v: &Value) -> Option<[f64; N]> {
    let list: Vec<f64> = v.as_array()?.iter().filter_map(Value::as_f64).collect();
    <[f64; N]>::try_from(list).ok()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::hero::frame::Frame;
    use crate::hero::geom::{BezelSpec, Outline};
    use crate::hero::mat::{self, metal};
    use crate::hero::part::Part;
    use crate::hero::Scene;

    fn args(line: &str) -> Vec<String> {
        line.split_whitespace().map(str::to_owned).collect()
    }

    /// A plate with a lathe, an extrusion and two materials, off the centre and at 2 px per 4K px.
    fn plate() -> Scene {
        let mut s = Scene::new("t", Frame::rect(-200.0, -80.0, 600.0, 240.0).scaled(2.0));
        let lip = mat::polished(metal::STEEL).named("lip");
        let wall = mat::brushed(metal::GUNMETAL).named("wall");
        s.add(Part::bezel(
            "tach",
            [100.0, 40.0],
            0.0,
            BezelSpec::ring(90.0, 12.0),
            [lip.clone(), wall.clone(), wall.clone(), lip],
        ));
        s.add(Part::extrude("bar", outline(), 4.0, 6.0, 1.5, wall));
        s
    }

    fn outline() -> Outline {
        Outline::rrect(20.0, -30.0, 80.0, 20.0, 4.0, 6)
    }

    /// The scene file as `blender::run` writes it, read back.
    fn file(s: &Scene) -> Value {
        serde_json::from_str(&s.to_json(Path::new("out")).to_string()).unwrap()
    }

    /// The trial's scene, with its data passes and folder set as the recipe's, to compare them.
    fn tried(s: &Scene, line: &str) -> Value {
        let job = Job::parse(&args(&format!("scene.json out {line}"))).unwrap();
        let (mut v, _) = job.scene(&file(s), bpy::HERO, &job.trials[0]).unwrap();
        v["passes"] = file(s)["passes"].clone();
        v["out"] = json!("out");
        v
    }

    fn fault(s: &Scene, line: &str) -> String {
        let job = Job::parse(&args(&format!("scene.json out {line}"))).unwrap();
        job.scene(&file(s), bpy::HERO, &job.trials[0]).unwrap_err().to_string()
    }

    /// The same keys, and every number within a millionth (or a millionth of itself).
    fn same(a: &Value, b: &Value, at: &str) {
        match (a, b) {
            (Value::Number(_), Value::Number(_)) => {
                let (x, y) = (num(a), num(b));
                assert!((x - y).abs() <= 2e-5 * x.abs().max(1.0), "{at}: {x} and {y}");
            }
            (Value::Array(x), Value::Array(y)) => {
                assert_eq!(x.len(), y.len(), "{at}");
                for (i, (x, y)) in x.iter().zip(y).enumerate() {
                    same(x, y, &format!("{at}[{i}]"));
                }
            }
            (Value::Object(x), Value::Object(y)) => {
                assert_eq!(x.keys().collect::<Vec<_>>(), y.keys().collect::<Vec<_>>(), "{at}");
                for (k, v) in x {
                    same(v, &y[k], &format!("{at}.{k}"));
                }
            }
            _ => assert_eq!(a, b, "{at}"),
        }
    }

    #[test]
    fn a_trial_with_no_change_draws_the_recipe_s_scene() {
        same(&tried(&plate(), ""), &file(&plate()), "scene");
    }

    #[test]
    fn numbers_typed_here_draw_what_they_draw_in_the_recipe() {
        let line = "--set rigs.key.power=0.8 --set rigs.key.az=-120 --set rigs.sky.el=60 --set rigs.sky.dist=900 \
                    --set rigs.sky2.size=[300,120] --set rigs.key.color=[1,0.9,0.8] --set rigs.hdri=0.3 \
                    --set rigs.exposure=0.5 --set materials.lip.rough=0.21 --set parts.bar.bevel=2.5 \
                    --set parts.bar.at=[35,-12] --set parts.bar.z=9 --set parts.bar.rot=15 --samples 64";
        let mut s = plate();
        s.samples = 64;
        s.rig.hdri = 0.3;
        s.rig.exposure = 0.5;
        for l in &mut s.rig.lights {
            match l.name {
                "key" => {
                    l.power = 0.8;
                    l.az = -120.0;
                    l.color = [1.0, 0.9, 0.8];
                }
                "sky" => {
                    l.el = 60.0;
                    l.dist = 900.0;
                }
                "sky2" => l.size = [300.0, 120.0],
                _ => {}
            }
        }
        for m in s
            .parts
            .iter_mut()
            .flat_map(|p| &mut p.mats)
            .filter(|m| m.name() == "lip")
        {
            *m = m.clone().rough(0.21);
        }
        let wall = s.parts[1].mats[0].clone();
        s.parts[1] = Part::extrude("bar", outline(), 9.0, 6.0, 2.5, wall).rotated(15.0);
        s.parts[1].at = [35.0, -12.0];
        let mut want = file(&s);
        // The height range of the data passes stays the file's: a look draws no data pass.
        want["height_range"] = file(&plate())["height_range"].clone();
        same(&tried(&plate(), line), &want, "scene");
    }

    #[test]
    fn a_crop_of_a_tilted_frame_aims_at_what_shows_there() {
        let mut scene = file(&plate());
        scene["frame"]["ortho_tilt"] = json!(60.0);
        crop(&mut scene, [20.0, -10.0, 120.0, 60.0]).unwrap();
        // The middle, (80, 20) on the screen, is (80, 40) on the plate: cos 60 degrees is 0.5.
        let centre = floats::<2>(&scene["frame"]["centre"]).unwrap();
        assert!(
            (centre[0] - 0.8).abs() < 1e-6 && (centre[1] + 0.4).abs() < 1e-6,
            "{centre:?}"
        );
    }

    #[test]
    fn a_crop_keeps_the_scale_and_a_smaller_picture_keeps_the_view() {
        let mut s = plate();
        s.frame = Frame::rect(20.0, -10.0, 120.0, 60.0).scaled(2.0);
        same(
            &tried(&plate(), "--crop 20,-10,120,60")["frame"],
            &file(&s)["frame"],
            "crop",
        );
        s.frame = Frame::rect(-200.0, -80.0, 600.0, 240.0).scaled(0.5);
        same(&tried(&plate(), "--scale 0.25")["frame"], &file(&s)["frame"], "scale");
        assert!((density(&tried(&plate(), "--scale 0.25")) - 0.5).abs() < 1e-6);
    }

    #[test]
    fn shared_changes_count_for_every_trial_and_its_own_only_for_that_one() {
        let job = Job::parse(&args(
            "s.json looks --set rigs.sky.power=0.2 --only bar --try soft --set materials.lip.rough=0.3 --try hard",
        ))
        .unwrap();
        let named: Vec<(String, usize)> = job
            .trials
            .iter()
            .map(|t| (t.name.clone().unwrap(), t.changes.len()))
            .collect();
        assert_eq!(named, [("soft".to_owned(), 2), ("hard".to_owned(), 1)]);
        assert_eq!(job.dir(&job.trials[0]), Path::new("looks").join("soft"));
        let (v, said) = job.scene(&file(&plate()), bpy::HERO, &job.trials[0]).unwrap();
        assert_eq!(names(&v["parts"]), "bar");
        assert_eq!(v["passes"]["data"], false);
        assert_eq!(
            said,
            ["rigs.sky.power: 0.14 -> 0.2", "materials.lip.rough: 0.05 -> 0.3"]
        );
        assert!(Job::parse(&args("s.json looks --try a --try a")).is_err());
        assert!(Job::parse(&args("s.json looks --samples many")).is_err());
        assert!(Job::parse(&args("s.json")).is_err());
    }

    #[test]
    fn a_slip_is_named_before_anything_is_drawn() {
        let s = plate();
        for (line, says) in [
            ("--set rigs.kye.power=1", "no light kye; there are key"),
            ("--set rigs.key.watts=1", "a light has power"),
            ("--set rigs.key.power=bright", "power takes a number"),
            (
                "--set materials.lipp.rough=0.2",
                "no material lipp; there are lip, wall",
            ),
            ("--set materials.lip.roughnes=0.2", "reads no setting called roughnes"),
            ("--set parts.tach.bevel=2", "that takes a build"),
            ("--set parts.nut.z=2", "no part nut; there are tach, bar"),
            ("--set samples=2", "asset-forge hero-scene"),
            ("--only nut", "there are tach, bar"),
        ] {
            let got = fault(&s, line);
            assert!(got.contains(says), "{line}: {got}");
        }
    }

    #[test]
    fn a_check_draws_nothing_and_a_recipe_s_folder_is_refused() {
        let root = std::env::temp_dir().join(format!("forge_look_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(root.join("master")).unwrap();
        let scene = root.join("hero_t.json");
        std::fs::write(&scene, file(&plate()).to_string()).unwrap();
        let paths = Paths::discover();
        let run = |out: &str, more: &str| {
            let mut a = vec![scene.display().to_string(), root.join(out).display().to_string()];
            a.extend(args(more));
            cli(&paths, &a)
        };
        run("look", "--check --set rigs.key.power=0.5").unwrap();
        assert!(!root.join("look").exists());
        std::fs::write(root.join("master").join("beauty_0.png"), b"a master").unwrap();
        let err = run("master", "--check").unwrap_err().to_string();
        assert!(err.contains("holds a recipe's render"), "{err}");
        let _ = std::fs::remove_dir_all(&root);
    }
}
