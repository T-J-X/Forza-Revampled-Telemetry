//! One export for every plate and sprite: the light keys of a render go to the FH6 drive as
//! masters, and the runtime files the kit loads are made from them, finished and measured.
//!
//! ```ignore
//! let out = scene.render(&ctx.paths, &scratch.join("plate"))?;
//! rows.extend(ship::ship(ctx, &scene, &out, &Ship::new("my_dash", "plate_cockpit", "the cockpit plate"))?);
//! rows.extend(ship::ship(ctx, &hand, &out2, &Ship::new("my_dash", "hand", "the hand").level(Level::Live))?);
//! ```
//!
//! Each key is box-filtered to 1:1 in linear light, rolled off under its cap (a part that moves
//! keeps its highlights), dithered, and then read by [`gate::check`]. When a key would come back
//! from Asset check, nothing is written to `assets/` and the error carries the numbers.
use crate::ctx::Ctx;
use crate::error::{tool_err, Result};
use crate::hero::gate::{self, Level, Report};
use crate::hero::{Rendered, Scene};
use crate::img::{self, Img};
use std::path::Path;

/// What to export, and how it is finished.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Ship<'a> {
    /// The dash's folder name: files go to `assets/clusters/<dash>/`.
    pub dash: &'a str,
    /// The files' stem: `<stem><mark><key>.png`.
    pub stem: &'a str,
    /// What stands between the stem and the key's number: `_k` (the default), or `_`.
    pub mark: &'a str,
    /// What it is, for the ledger.
    pub what: &'a str,
    /// The brightness limits it is held to.
    pub level: Level,
    /// The highlight roll-off `(knee, cap)` in linear light, or `None` to leave highlights alone.
    pub roll_off: Option<(f32, f32)>,
    /// Stops of light added to the master before the roll-off: see [`Ship::gain`].
    pub gain: f32,
}

impl<'a> Ship<'a> {
    /// A static part under the normal limits, named `<stem>_k0.png`, `_k1`, `_k2`.
    #[must_use]
    pub fn new(dash: &'a str, stem: &'a str, what: &'a str) -> Self {
        Self {
            dash,
            stem,
            mark: "_k",
            what,
            level: Level::Normal,
            roll_off: roll_off(Level::Normal),
            gain: 0.0,
        }
    }

    /// Holds it to another level, with that level's own roll-off.
    #[must_use]
    pub fn level(mut self, level: Level) -> Self {
        self.level = level;
        self.roll_off = roll_off(level);
        self
    }

    /// Finished as the film is, for a part rendered under [`super::rig::Rig::film`]: the highlights roll
    /// off from [`FILM_KNEE`], well under the lip of a rim, so the lip keeps its shape under the cap.
    #[must_use]
    pub fn film(mut self) -> Self {
        self.roll_off = Some(FILM_KNEE);
        self
    }

    /// Lights the finished master by `stops` more, without another render. [`ship`] prints how much room a
    /// plate has under the caps; give the same number to every part of the dash that stands in one light.
    #[must_use]
    pub fn gain(mut self, stops: f32) -> Self {
        self.gain = stops;
        self
    }

    /// Names the files `<stem>_0.png` instead of `<stem>_k0.png`.
    #[must_use]
    pub fn plain_names(mut self) -> Self {
        self.mark = "_";
        self
    }

    fn file(&self, key: usize) -> String {
        format!("{}{}{key}.png", self.stem, self.mark)
    }
}

/// The film's own exposure. A plate is never lit brighter than that.
const FILM_OWN: f32 = -3.0;

/// The film's roll-off: from 0.12 towards 0.34, just under the cap (0.35 once dithered). At -4.5 stops the
/// body of real metal lies far below the knee, so only the glints are touched.
pub const FILM_KNEE: (f32, f32) = (0.12, 0.34);

/// A master rendered at twice its size on the screen under [`super::rig::Rig::film`], brought to its
/// runtime picture in one call: box-filtered to 1:1 in linear light, its glints rolled off as
/// [`FILM_KNEE`] says, dithered. For a recipe that puts layers together itself; [`ship`] with
/// [`Ship::film`] does the same and also checks, stores and lists the files.
#[must_use]
pub fn film(master: &Img, seed: u32) -> Img {
    finish(&master.to_channels(4), 2, Some(FILM_KNEE), seed)
}

/// The roll-off each level starts from. A lower knee flattens the crest (RattrapanteSector v1.4,
/// knee 0.10 under a ceiling of 0.20); a cap at the limit itself would pass it once dithered.
pub(super) fn roll_off(level: Level) -> Option<(f32, f32)> {
    match level {
        Level::Normal => Some((0.20, 0.34)),
        Level::Print => Some((0.55, 0.74)),
        Level::Live => None,
    }
}

/// Exports every light key of `out`, the render of `scene`, and returns one ledger row per file.
///
/// # Errors
/// When the render is under 2 px per 4K px, a key is outside its limits, the masters store is
/// absent, or a file cannot be read or written.
pub fn ship(ctx: &Ctx, scene: &Scene, out: &Rendered, s: &Ship) -> Result<Vec<String>> {
    let factor = scale(scene)?;
    let mut keys: Vec<(Img, Report)> = Vec::with_capacity(out.beauty.len());
    for (i, path) in out.beauty.iter().enumerate() {
        let mut master = img::load(path)?.to_channels(4);
        img::gain(&mut master, s.gain);
        let im = finish(&master, factor, s.roll_off, i as u32);
        let report = gate::check(&im, s.level);
        println!("  {}: {report}", s.file(i));
        for note in report.notes() {
            println!("    look: {note}");
        }
        for line in rims(scene, &im) {
            println!("    {line}");
        }
        keys.push((im, report));
    }
    let room = keys.iter().map(|(_, r)| r.room()).fold(f32::MAX, f32::min);
    let room = room.min(FILM_OWN - scene.rig.exposure - s.gain);
    if s.level == Level::Normal && !keys.is_empty() && room >= 0.25 {
        println!(
            "    look: room for {room:.1} stops more light under the caps: Ship::gain({:.1})",
            s.gain + room
        );
    }
    let faults: Vec<String> = keys
        .iter()
        .enumerate()
        .flat_map(|(i, (_, r))| r.faults().into_iter().map(move |f| (i, f)))
        .map(|(i, f)| format!("{}: {f}", s.file(i)))
        .collect();
    if !faults.is_empty() {
        return Err(tool_err(
            "gate",
            format!(
                "{} would come back from Asset check, so nothing was written: {}",
                s.stem,
                faults.join("; ")
            ),
        ));
    }

    // Masters first: a runtime file is never without the render it came from. With `--masters` the
    // render itself has already copied its passes there.
    let job = format!("hero_{}", scene.name);
    let store = match &ctx.paths.masters {
        Some(dir) => dir.clone(),
        None => {
            let dir = crate::lane::masters_dir(s.dash)?;
            crate::lane::sink_dir(&dir, &job, &out.dir)?;
            dir
        }
    }
    .join(crate::lane::safe_name(&job));
    let sheet = store.join(format!("{}_1to1.png", s.stem));
    img::save_png(&one_to_one(keys.iter().map(|(im, _)| im)), &sheet, false, true)?;
    println!("  1:1 sheet: {}", sheet.display());

    let azimuths = azimuths(scene);
    let mut rows = Vec::with_capacity(keys.len());
    for (i, (im, report)) in keys.iter().enumerate() {
        let name = s.file(i);
        let bytes = img::save_png(im, &ctx.abs(&format!("assets/clusters/{}/{name}", s.dash)), false, true)?;
        let made = format!("{}x{} | {} KB", im.w, im.h, bytes / 1024);
        rows.push(row(scene, s, i, factor, &made, report, azimuths.get(i).copied()));
    }
    Ok(rows)
}

/// One line for each round rim of `scene`, measured on `im`, its picture at 1:1.
pub(super) fn rims(scene: &Scene, im: &Img) -> Vec<String> {
    let (x0, y0) = (scene.frame.x, scene.frame.y);
    let seen = scene.parts.iter().filter(|p| p.seen == super::part::Seen::Yes);
    seen.flat_map(|p| p.lips.iter().map(move |l| (p, l)))
        .filter(|(_, l)| l.r[0] >= 12.0)
        .filter_map(|(p, l)| {
            let times = gate::rim(im, [l.at[0] - x0, l.at[1] - y0], l.r)?;
            Some(gate::rim_line(&format!("{} r {:.0}", p.name, l.r[0]), times))
        })
        .collect()
}

/// One Markdown row: file, kind, size and bytes (`made`), generator, licence, used for.
fn row(scene: &Scene, s: &Ship, i: usize, factor: usize, made: &str, r: &Report, az: Option<f32>) -> String {
    let rolled = s.roll_off.map_or_else(
        || "highlights as rendered".to_owned(),
        |(knee, cap)| format!("highlights rolled off from {knee} towards {cap}"),
    );
    let rolled = if s.gain == 0.0 {
        rolled
    } else {
        format!("lit {:+.2} stops, {rolled}", s.gain)
    };
    format!(
        "| `{}` | colour, straight alpha | {made} | blender:hero (Cycles {} samples, seed 0, master `hero_{}/beauty_{i}.png` at {factor} px per 4K px, box-filtered to 1:1, {rolled}, dithered); key azimuth {:.0}°; gate {}: median {:.3}, p95 {:.3}, max {:.3} | MIT (asset-forge) | {} |",
        s.file(i),
        scene.samples,
        scene.name,
        az.unwrap_or(0.0),
        s.level.name(),
        r.median,
        r.p95,
        r.max,
        s.what,
    )
}

/// Render px per 4K px, a whole number of 2 or more: Asset check's line A8 wants a sprite's master
/// at twice its size on screen.
fn scale(scene: &Scene) -> Result<usize> {
    let s = scene.frame.scale;
    let whole = s.round();
    if whole < 2.0 || (s - whole).abs() > 1e-3 {
        return Err(tool_err(
            "gate",
            format!(
                "{} renders at {s} px per 4K px: a master is 2x or more, in whole steps (Frame::scaled(2.0))",
                scene.name
            ),
        ));
    }
    Ok(whole as usize)
}

/// The key azimuth of every beauty pass, the rest key first.
fn azimuths(scene: &Scene) -> Vec<f32> {
    scene
        .rigs()
        .iter()
        .map(|r| r.lights.first().map_or(0.0, |l| l.az))
        .collect()
}

/// A master brought to its runtime file: 1:1, rolled off, dithered, and rounded to the 8-bit
/// steps the file holds, so the gate reads what the kit will load.
pub(super) fn finish(master: &Img, factor: usize, roll_off: Option<(f32, f32)>, seed: u32) -> Img {
    let mut im = img::box_down(master, factor);
    if let Some((knee, cap)) = roll_off {
        img::cap_highlights(&mut im, knee, cap);
    }
    img::dither_8bit(&mut im, seed);
    for v in &mut im.data {
        *v = (v.clamp(0.0, 1.0) * 255.0).round() / 255.0;
    }
    im
}

/// Every key at 1:1 on black, stacked (side by side when they are taller than wide): the picture
/// to put beside the real photo.
pub(super) fn one_to_one<'a>(keys: impl Iterator<Item = &'a Img> + Clone) -> Img {
    const GAP: usize = 16;
    let w = keys.clone().map(|k| k.w).max().unwrap_or(1);
    let h = keys.clone().map(|k| k.h).max().unwrap_or(1);
    let n = keys.clone().count().max(1);
    let (dx, dy) = if h > w { (w + GAP, 0) } else { (0, h + GAP) };
    let mut sheet = Img::from_fn(w + dx * (n - 1), h + dy * (n - 1), 3, |_, _| [0.0; 4]);
    for (i, key) in keys.enumerate() {
        for y in 0..key.h {
            for x in 0..key.w {
                // Over black, coverage scales the light, not the stored value.
                let a = key.get(x, y, 3);
                for c in 0..3 {
                    let v = img::srgb_encode(img::srgb_decode(key.get(x, y, c)) * a);
                    sheet.set(x + dx * i, y + dy * i, c, v);
                }
            }
        }
    }
    sheet
}

/// The scratch folder's `beauty_<i>.png` paths of a finished render, for a recipe that re-exports
/// without rendering.
#[must_use]
pub fn keys_in(dir: &Path) -> Vec<std::path::PathBuf> {
    (0..)
        .map(|i| dir.join(format!("beauty_{i}.png")))
        .take_while(|p| p.is_file())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::hero::frame::Frame;
    use std::path::PathBuf;

    /// A 2x master of a turned bar, 480x400: a dark body with a bright, narrow crest, in a light that dies
    /// away to a half along it.
    fn master(peak: f32) -> Img {
        Img::from_fn(480, 400, 4, |x, y| {
            let d = (y as f32 - 200.0) / 4.0;
            let grain = 1.0 + 0.1 * (img::hash_unit(x as u32, y as u32, 0, 9) - 0.5);
            let along = 1.0 - 0.5 * x as f32 / 480.0;
            let v = img::srgb_encode((0.012 + peak * (-0.5 * d * d).exp()) * grain * along);
            [v, v, v, if x < 440 { 1.0 } else { 0.0 }]
        })
    }

    /// A context whose repo root and masters folder are both a fresh folder under temp.
    fn bench(name: &str) -> (Ctx, PathBuf) {
        let root = std::env::temp_dir().join(format!("forge_ship_{name}_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(root.join("render")).unwrap();
        let mut paths = crate::paths::Paths::discover();
        paths.root = root.clone();
        paths.masters = Some(root.join("masters"));
        (Ctx::new(paths, false, None).unwrap(), root)
    }

    fn rendered(root: &Path, keys: &[Img]) -> Rendered {
        let dir = root.join("render");
        for (i, k) in keys.iter().enumerate() {
            img::save_png(k, &dir.join(format!("beauty_{i}.png")), true, false).unwrap();
        }
        Rendered {
            beauty: keys_in(&dir),
            dir,
            normal: None,
            height: None,
            depth: None,
            ao: None,
            rmh: None,
            emission: None,
        }
    }

    fn scene(scale: f32) -> Scene {
        Scene::new("bar", Frame::rect(0.0, 0.0, 240.0, 200.0).scaled(scale))
    }

    #[test]
    fn a_finished_key_is_half_the_master_under_the_cap_and_in_8_bit_steps() {
        let im = finish(&master(0.9), 2, Some((0.20, 0.34)), 0);
        assert_eq!((im.w, im.h, im.c), (240, 200, 4));
        let r = gate::check(&im, Level::Normal);
        assert!(r.max < 0.35 && r.max > 0.30, "{r}");
        assert!(im.data.iter().all(|v| ((v * 255.0).round() - v * 255.0).abs() < 1e-3));
        // A part that moves keeps its glint.
        let live = finish(&master(0.9), 2, None, 0);
        assert!(gate::check(&live, Level::Live).max > 0.7);
    }

    #[test]
    fn a_plate_inside_the_limits_writes_its_files_its_sheet_and_its_rows() {
        let (ctx, root) = bench("ok");
        let out = rendered(&root, &[master(0.6), master(0.5), master(0.4)]);
        let s = Ship::new("test_dash", "plate", "a turned bar");
        let rows = ship(&ctx, &scene(2.0), &out, &s).unwrap();
        assert_eq!(rows.len(), 3);
        for (row, az) in rows.iter().zip(crate::hero::rig::SWING) {
            assert!(row.contains("240x200"), "{row}");
            assert!(row.contains(&format!("key azimuth {az:.0}°")), "{row}");
        }
        assert!(rows[1].starts_with("| `plate_k1.png` |"), "{}", rows[1]);
        let kept = img::load(&root.join("assets/clusters/test_dash/plate_k2.png")).unwrap();
        assert_eq!((kept.w, kept.h), (240, 200));
        let sheet = img::load(&root.join("masters/hero_bar/plate_1to1.png")).unwrap();
        assert_eq!((sheet.w, sheet.h), (240, 3 * 200 + 2 * 16));
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn a_gain_lights_every_key_and_stands_in_the_ledger() {
        let (ctx, root) = bench("gain");
        let out = rendered(&root, &[master(0.10)]);
        let median = |s: &Ship| {
            ship(&ctx, &scene(2.0), &out, s).unwrap();
            let kept = img::load(&root.join("assets/clusters/test_dash/plate_k0.png")).unwrap();
            gate::check(&kept, Level::Normal).median
        };
        let plain = Ship::new("test_dash", "plate", "a turned bar").film();
        let (before, after) = (median(&plain), median(&plain.gain(1.0)));
        assert!((after / before - 2.0).abs() < 0.15, "{before} {after}");
        let row = &ship(&ctx, &scene(2.0), &out, &plain.gain(1.0)).unwrap()[0];
        assert!(
            row.contains("lit +1.00 stops, highlights rolled off from 0.12"),
            "{row}"
        );
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn a_plate_that_would_come_back_writes_nothing_and_says_why() {
        let (ctx, root) = bench("no");
        // Half of the second key is one bright tone: no roll-off can save it.
        let card = Img::from_fn(480, 400, 4, |_, y| {
            let v = if y < 200 { 0.62 } else { 0.1 };
            [v, v, v, 1.0]
        });
        let out = rendered(&root, &[master(0.5), card]);
        let s = Ship::new("test_dash", "plate", "a card").plain_names();
        let err = ship(&ctx, &scene(2.0), &out, &s).unwrap_err().to_string();
        assert!(
            err.contains("plate_1.png") && err.contains("one even lit tone"),
            "{err}"
        );
        assert!(!err.contains("plate_0.png"), "{err}");
        assert!(!root.join("assets").exists() && !root.join("masters").exists());
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn a_render_at_screen_size_is_no_master() {
        assert!(scale(&scene(1.0)).is_err());
        assert!(scale(&scene(2.5)).is_err());
        assert_eq!(scale(&scene(2.0)).ok(), Some(2));
        assert_eq!(scale(&scene(4.0)).ok(), Some(4));
    }

    #[test]
    fn the_films_finish_keeps_the_body_and_brings_the_glints_under_the_cap() {
        let lit = |x: usize| if x < 20 { 0.05 } else { 0.9 };
        let master = Img::from_fn(40, 40, 4, |x, _| {
            let v = img::srgb_encode(lit(x));
            [v, v, v, 1.0]
        });
        let im = film(&master, 1);
        assert_eq!((im.w, im.h), (20, 20));
        let at = |x: usize| img::luma(im.get(x, 9, 0), im.get(x, 9, 1), im.get(x, 9, 2));
        assert!((at(3) - 0.05).abs() < 0.003, "{}", at(3));
        assert!((0.32..0.35).contains(&at(15)), "{}", at(15));
        assert_eq!(Ship::new("d", "s", "w").film().roll_off, Some(FILM_KNEE));
    }

    #[test]
    fn each_level_starts_from_a_roll_off_that_stays_under_its_limit() {
        for level in [Level::Normal, Level::Print] {
            let (knee, cap) = Ship::new("d", "s", "w").level(level).roll_off.unwrap();
            assert!(knee < cap && cap < level.max().unwrap());
        }
        assert_eq!(Ship::new("d", "s", "w").level(Level::Live).roll_off, None);
    }
}
