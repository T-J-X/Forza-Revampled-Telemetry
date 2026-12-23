//! SkylineR34Mfd's hardware (`assets/clusters/skyline_r34_mfd/`, listed in the `ASSETS.md` beside it):
//! the R34 GT-R's instrument unit out of Blender, for the dash to draw under its live print and light.
//!
//! One lit scene ([`scene`]) makes every picture, so the hood shades the panel and the panel's edge shades
//! the faces in each of them. The dash lays them over one another in this order:
//!
//! | Picture | What it is | How it is drawn |
//! |---|---|---|
//! | `dials_sheen` | the two faces in black, with the shadow of their rims | as it is |
//! | `dials_paint` | what light paint on the faces shows more than black | added, in the colour of the driver's face |
//! | `unit_fittings` | rings, screws, caps, the windows' glass, the REV. lens | as it is |
//! | `screen_ground` | the display's blue-black ground with what its glass mirrors | under the display's live picture |
//! | `screen_shadow` | what the display's frame throws on its picture | laid over the live picture |
//! | `unit_housing` | hood, panel, lamp bay and the display's housing | as it is; the driver's housing switch leaves it out |
//! | `rev_light` | the light of the REV. lamp on its lens and round it | added while the lamp is lit |
//! | `needle`, `needle_light` | a needle's body in eight lights, and the light in its bar | turned over the print; the light added in the needle's colour |
//!
//! No picture has a figure, a letter or a tick in it: the dash draws those. No part needs a ComfyUI
//! texture: the car's own are brushed metal, plain moulded plastic and a smooth printed film.
//!
//! `cargo run --release -p asset-forge -- build --set skyline_r34_mfd`, on the graphics card's line. Each
//! scene is kept by its fingerprint, so a build with nothing changed renders nothing.
use crate::ctx::Ctx;
use crate::error::{io_err, tool_err, Result};
use crate::hero::gate::Level;
use crate::hero::ship::{film, ship, Ship};
use crate::hero::{Rendered, Scene};
use crate::img::{self, Img};
use crate::lane;
use scene::Layer;
use std::path::Path;

mod scene;

/// The dash's folder: its pictures go to `assets/clusters/<dash>/`.
const DASH: &str = "skyline_r34_mfd";
/// The grey the faces' paint is rendered in. The dash divides its face colour by it.
pub const PAINT: f32 = 0.8;

/// The plates that go out as they come from the scene.
const PLATES: [(Layer, &str, &str); 3] = [
    (
        Layer::Housing,
        "unit_housing",
        "the hood, the brushed panel, the lamp bay and the display's housing; empty in the two wells and in the display's window",
    ),
    (
        Layer::Fittings,
        "unit_fittings",
        "the wells' black rings, the screws and caps, the glass of the gear window, the odometer's frame and glass, the REV. lens unlit",
    ),
    (
        Layer::Faces(0.0),
        "dials_sheen",
        "the two faces in black: their sheen and nothing else, under the print",
    ),
];

/// The display with nothing on it: its light at the top left and at the foot (sRGB, 8 bit), and the way
/// from one to the other (px), as on the board.
const GROUND: [[f32; 3]; 2] = [[9.0, 10.0, 20.0], [4.0, 5.0, 10.0]];
const GROUND_RUN: [f32; 2] = [60.0, 180.0];

/// Renders the pictures, writes them and the dash's ledger.
pub fn build(ctx: &mut Ctx) -> Result<()> {
    let ctx = &*ctx;
    make(ctx, |scene, dir| scene.render(&ctx.paths, dir))
}

/// [`build`] with a way to render of its own: the tests send sketches through it.
fn make(ctx: &Ctx, render: impl Fn(&Scene, &Path) -> Result<Rendered>) -> Result<()> {
    let scratch = ctx.scratch(DASH)?;
    let mut rows: Vec<String> = Vec::new();
    let mut black = None;
    let still = scene::still(false)?;
    for (layer, stem, what) in PLATES {
        let s = scene::plate(&still, layer);
        let out = render(&s, &scratch.join(stem))?;
        let mut plate = Ship::new(DASH, stem, what).film();
        if matches!(layer, Layer::Faces(_)) {
            plate = plate.gain(-scene::FAINT);
            black = Some(out.clone());
        }
        rows.extend(ship(ctx, &s, &out, &plate)?);
    }

    // The faces once more in a light grey, and what that shows more than the black ones.
    let black = black.ok_or_else(|| tool_err("skyline_r34_mfd", "no picture of the black faces"))?;
    let s = scene::plate(&still, Layer::Faces(PAINT));
    let grey = render(&s, &scratch.join("dials_grey"))?;
    let paint = without(&grey, &black, &scratch.join("dials_paint"))?;
    // How bright it gets is up to the face's colour, so it goes out as it is: rolled off, a white face would
    // lose its light.
    let what = "the paint of the two faces at an albedo of 0.8, without the sheen; added in the face's colour";
    rows.extend(ship(
        ctx,
        &s,
        &paint,
        &Ship::new(DASH, "dials_paint", what).level(Level::Live),
    )?);

    let s = scene::screen_shadow(&still);
    let out = render(&s, &scratch.join("screen_shadow"))?;
    let what = (
        "screen_shadow",
        "shadow, black with alpha",
        "the shadow of the display's frame on its live picture",
    );
    rows.extend(faint(ctx, &s, &out, what, film)?);
    let s = scene::plate(&still, Layer::Screen);
    let out = render(&s, &scratch.join("screen_glass"))?;
    let what = (
        "screen_ground",
        "ground, dithered",
        "the display's ground with what its glass mirrors, under its live picture",
    );
    rows.extend(faint(ctx, &s, &out, what, ground)?);

    let s = scene::needle_body();
    let out = render(&s, &scratch.join("needle"))?;
    let what =
        "a needle upright on its pivot, its bar dark; the light stands an eighth of a turn on from picture to picture";
    rows.extend(ship(ctx, &s, &out, &Ship::new(DASH, "needle", what).film())?);

    for (s, stem, what) in [
        (
            scene::needle_light(),
            "needle_light",
            "the light in a needle's bar, white; added in the needle's colour",
        ),
        (
            scene::rev_light()?,
            "rev_light",
            "the light of the REV. lamp on its lens and on the housing round it, white; added in the lamp's colour",
        ),
    ] {
        let out = render(&s, &scratch.join(stem))?;
        let lamp = first_lamp(&out, &scratch.join(format!("{stem}_white")))?;
        rows.extend(ship(ctx, &s, &lamp, &Ship::new(DASH, stem, what).level(Level::Live))?);
    }

    img::write_file(
        &ctx.abs(&format!("assets/clusters/{DASH}/ASSETS.md")),
        ledger(&rows).as_bytes(),
    )?;
    println!(
        "  wrote assets/clusters/{DASH}/ ({} pictures and ASSETS.md)",
        rows.len()
    );
    Ok(())
}

/// The dash's own ledger.
fn ledger(rows: &[String]) -> String {
    format!(
        "# SkylineR34Mfd assets\n\nBuilt by `cargo run --release -p asset-forge -- build --set skyline_r34_mfd` \
         (`tools/asset-forge/src/recipes/skyline_r34_mfd.rs`, which says how the dash lays them over one another). \
         The dash draws plain shapes for every file that is missing. The masters, at twice this size, are in the \
         dash's masters folder.\n\n| File | Kind | Size | Bytes | Generator | Licence | Used for |\n\
         |---|---|---|---|---|---|---|\n{}\n",
        rows.join("\n")
    )
}

/// `lit` minus `dark`, light for light: two renders of one scene that differ in a paint alone.
fn paint_alone(lit: &Img, dark: &Img) -> Img {
    Img::from_fn(lit.w, lit.h, 4, |x, y| {
        let more = |c| {
            let light = img::srgb_decode(lit.get(x, y, c)) - img::srgb_decode(dark.get(x, y, c));
            img::srgb_encode(light.max(0.0))
        };
        [more(0), more(1), more(2), lit.get(x, y, 3)]
    })
}

/// A picture that was rendered [`scene::FAINT`] stops brighter, in its own light again.
fn dimmed(mut im: Img) -> Img {
    img::gain(&mut im, -scene::FAINT);
    im
}

/// [`paint_alone`] for every angle of the light, as a render of its own in `dir`. `dark` is a faint one.
fn without(lit: &Rendered, dark: &Rendered, dir: &Path) -> Result<Rendered> {
    if lit.beauty.len() != dark.beauty.len() {
        return Err(tool_err(
            DASH,
            "the grey and the black faces have not the same angles of the light",
        ));
    }
    let pictures = lit.beauty.iter().zip(&dark.beauty);
    let made = pictures.map(|(a, b)| Ok(paint_alone(&img::load(a)?, &dimmed(img::load(b)?))));
    as_render(made, lit, dir)
}

/// The lamps in the red channel of a light pass, as a white picture.
fn first_lamp(out: &Rendered, dir: &Path) -> Result<Rendered> {
    let path = out
        .emission
        .as_ref()
        .ok_or_else(|| tool_err(DASH, "the light pass gave no picture"))?;
    let [lamp, ..] = img::split_groups(&img::load(path)?);
    as_render([Ok(lamp)].into_iter(), out, dir)
}

/// Pictures made from the render `of`, kept as 16-bit masters in `dir`.
fn as_render(pictures: impl Iterator<Item = Result<Img>>, of: &Rendered, dir: &Path) -> Result<Rendered> {
    std::fs::create_dir_all(dir).map_err(|e| io_err(dir, e))?;
    let mut beauty = Vec::new();
    for (i, picture) in pictures.enumerate() {
        let path = dir.join(format!("beauty_{i}.png"));
        img::save_png(&picture?, &path, true, false)?;
        beauty.push(path);
    }
    Ok(Rendered {
        dir: dir.into(),
        beauty,
        ..of.clone()
    })
}

/// The display's ground at 1:1: its own light and what `glass` mirrors, which is a faint render. In whole
/// 8-bit steps it would show as bands, so it is dithered.
fn ground(glass: &Img, seed: u32) -> Img {
    let mirrored = dimmed(img::box_down(&glass.to_channels(4), 2));
    let [dx, dy] = GROUND_RUN;
    let mut im = Img::from_fn(mirrored.w, mirrored.h, 3, |x, y| {
        let t = ((x as f32 + 0.5) * dx + (y as f32 + 0.5) * dy) / (dx * dx + dy * dy);
        let own = |c: usize| {
            let [top, foot] = GROUND.map(|stop| img::srgb_decode(stop[c.min(2)] / 255.0));
            top + (foot - top) * t.clamp(0.0, 1.0)
        };
        std::array::from_fn(|c| {
            let more = img::srgb_decode(mirrored.get(x, y, c.min(2))) * mirrored.get(x, y, 3);
            img::srgb_encode(own(c) + more)
        })
    });
    img::dither_8bit(&mut im, seed);
    im
}

/// Writes a picture for each angle of the light that has too little light in it for [`ship`], whose gate
/// takes it for a black one: `make` finishes it from the render and the angle's number.
fn faint(
    ctx: &Ctx,
    s: &Scene,
    out: &Rendered,
    (stem, kind, what): (&str, &str, &str),
    make: impl Fn(&Img, u32) -> Img,
) -> Result<Vec<String>> {
    if ctx.paths.masters.is_none() {
        lane::sink_dir(&lane::masters_dir(DASH)?, &format!("hero_{}", s.name), &out.dir)?;
    }
    let mut rows = Vec::new();
    for (i, path) in out.beauty.iter().enumerate() {
        let (im, name) = (make(&img::load(path)?, i as u32), format!("{stem}_k{i}.png"));
        let bytes = img::save_png(&im, &ctx.abs(&format!("assets/clusters/{DASH}/{name}")), false, true)?;
        rows.push(format!(
            "| `{name}` | {kind} | {}x{} | {} KB | blender:hero (Cycles {} samples, seed 0, master `hero_{}/beauty_{i}.png` at 2 px per 4K px, box-filtered to 1:1) | MIT (asset-forge) | {what} |",
            im.w,
            im.h,
            bytes / 1024,
            s.samples,
            s.name,
        ));
    }
    Ok(rows)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn paint_is_what_a_light_face_shows_more_than_a_black_one() {
        let face = |paint: f32| {
            Img::from_fn(8, 1, 4, |x, _| {
                let v = img::srgb_encode(0.004 * x as f32 + paint * 0.1);
                [v, v, v, if x < 6 { 1.0 } else { 0.5 }]
            })
        };
        let (black, grey) = (face(0.0), face(PAINT));
        let paint = paint_alone(&grey, &black);
        for x in 0..8 {
            let light = img::srgb_decode(paint.get(x, 0, 1));
            assert!((light - 0.08).abs() < 1e-3, "{light} at {x}");
            assert_eq!(paint.get(x, 0, 3), grey.get(x, 0, 3));
        }
        // Noise that makes the black face the lighter one leaves nothing, never a hole.
        assert!(paint_alone(&black, &grey).data.chunks(4).all(|p| p[..3] == [0.0; 3]));
    }

    #[test]
    fn the_displays_ground_has_no_bands_and_shows_what_its_glass_mirrors() {
        // A display that mirrors something in its left half alone.
        let more = 0.004;
        let glass = Img::from_fn(616, 360, 4, |x, _| {
            let v = img::srgb_encode(if x < 308 { more * scene::FAINT.exp2() } else { 0.0 });
            [v, v, v, 1.0]
        });
        let im = ground(&glass, 1);
        assert_eq!((im.w, im.h, im.c), (308, 180, 3));
        let mean = |x0: usize, y0: usize| {
            let light = (0..400).map(|k| img::srgb_decode(im.get(x0 + k % 20, y0 + k / 20, 1)));
            light.sum::<f32>() / 400.0
        };
        let at = |level: f32| img::srgb_decode(level / 255.0);
        assert!((mean(0, 0) - at(9.7) - more).abs() < 2e-4, "{}", mean(0, 0));
        assert!((mean(288, 160) - at(5.0)).abs() < 2e-4, "{}", mean(288, 160));
        // Along one row of the plain half the level is nearly even; stored in 8 bits it is still mixed.
        let row: std::collections::BTreeSet<i32> =
            (160..200).map(|x| (im.get(x, 60, 1) * 255.0).round() as i32).collect();
        assert!(row.len() > 1, "{row:?}");
    }

    #[test]
    fn a_lamp_becomes_a_white_picture_of_its_own() {
        let dir = std::env::temp_dir().join(format!("forge_r34_{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let light = Img::from_fn(4, 4, 4, |x, _| [x as f32 / 3.0, 0.1, 0.0, 1.0]);
        let path = dir.join("emission.png");
        img::save_png(&light, &path, true, false).unwrap();
        let mut out = Rendered {
            dir: dir.clone(),
            beauty: Vec::new(),
            normal: None,
            height: None,
            depth: None,
            ao: None,
            rmh: None,
            emission: Some(path),
        };
        let lamp = first_lamp(&out, &dir.join("white")).unwrap();
        let im = img::load(&lamp.beauty[0]).unwrap();
        assert_eq!(lamp.beauty.len(), 1);
        for x in 0..4 {
            let want = x as f32 / 3.0;
            assert!((0..3).all(|c| (im.get(x, 1, c) - want).abs() < 1e-3), "{x}");
        }
        out.emission = None;
        assert!(first_lamp(&out, &dir).is_err());
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// A sketch in place of a render, with the render's own check for a black or an empty picture. Coarse and
    /// blown up to the size a master has, and one for all angles of the light: a sketch takes its time for
    /// the lamps, not for the pixels.
    fn sketched(s: &Scene, dir: &Path) -> Result<Rendered> {
        use crate::hero::part::Seen;
        use crate::hero::{plate_stats, sketch};
        std::fs::create_dir_all(dir).map_err(|e| io_err(dir, e))?;
        let mut quick = s.clone();
        let times = if s.frame.w > 400.0 { 8 } else { 2 };
        quick.frame.scale /= times as f32;
        if s.passes.emission {
            quick.rig.hdri = 0.0;
            quick.rig.lights.truncate(1);
            quick.rig.lights[0].power = 0.0;
        }
        let im = sketch::draw(&quick)?;
        let stats = plate_stats(&im);
        println!("  {}: {stats}", s.name);
        let shadow = s.parts.iter().any(|p| p.seen == Seen::Shadow);
        if let Some(why) = stats.fault().filter(|_| !shadow) {
            return Err(tool_err("trial", format!("{}: {why} ({stats})", s.name)));
        }
        let im = im.resize(im.w * times, im.h * times, false);
        let keep = |name: String| {
            let path = dir.join(name);
            img::save_png(&im, &path, true, false)?;
            Ok(path)
        };
        let lamp = s.passes.emission.then(|| keep("emission.png".into())).transpose()?;
        let keys = if lamp.is_some() { 0 } else { s.rigs().len() };
        Ok(Rendered {
            dir: dir.into(),
            beauty: (0..keys)
                .map(|i| keep(format!("beauty_{i}.png")))
                .collect::<Result<_>>()?,
            normal: None,
            height: None,
            depth: None,
            ao: None,
            rmh: None,
            emission: lamp,
        })
    }

    /// The whole build on the processor, with sketches in place of the renders: it finds the picture that the
    /// render's check or the gate would send back, before the job has waited for the card. Nothing it writes
    /// is for use. `R34_TRIAL=<folder> cargo test -p asset-forge the_build_on_trial -- --nocapture`
    #[test]
    fn the_build_on_trial() {
        let Some(root) = std::env::var_os("R34_TRIAL").map(std::path::PathBuf::from) else {
            return;
        };
        let mut paths = crate::paths::Paths::discover();
        paths.scratch = root.join("renders");
        paths.masters = Some(root.join("masters"));
        paths.root = root;
        let ctx = Ctx::new(paths, false, None).unwrap();
        make(&ctx, sketched).unwrap();
    }

    #[test]
    fn the_ledger_has_a_row_for_every_picture() {
        let md = ledger(&["| `a_k0.png` | x |".into(), "| `a_k1.png` | x |".into()]);
        let table: Vec<&str> = md.lines().filter(|l| l.starts_with('|')).collect();
        assert_eq!(table.len(), 4, "{md}");
        let mut stems: Vec<&str> = PLATES.iter().map(|(_, stem, _)| *stem).collect();
        stems.sort_unstable();
        stems.dedup();
        assert_eq!(stems.len(), PLATES.len());
    }
}
