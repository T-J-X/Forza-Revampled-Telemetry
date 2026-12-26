//! `asset-forge hero-smoke`: one small hero-library render that proves the whole Blender path
//! (asset-forge → headless Blender 5.3 → Cycles on the GPU → plate on disk) in well under a
//! minute. It renders the hero demo's hardware plate (leather hood, sunray faces, titanium
//! bezels, sapphire jewels) with the procedural leather, at a quarter of the cockpit envelope,
//! rest key only, and fails unless Blender rendered on the GPU and the plate is lit hardware.
//! Run it through `gpu-lock run --lane local`; it writes only under the scratch folder.
use super::{demo, plate_stats, Passes};
use crate::error::{io_err, tool_err, Result};
use crate::img;
use crate::paths::Paths;
use std::time::Instant;

/// The scene name (and so the scratch log `blender/hero_<NAME>.log`).
const NAME: &str = "smoke_hw";

/// Renders the smoke plate and prints device, time and plate stats.
pub fn run(paths: &Paths, cpu_ok: bool) -> Result<()> {
    let out = paths.scratch.join("hero-smoke");
    std::fs::create_dir_all(&out).map_err(|e| io_err(&out, e))?;
    // Always render: drop the cache stamp so a fresh plate proves the path today.
    let stamp = out.join(".fp");
    if stamp.is_file() {
        std::fs::remove_file(&stamp).map_err(|e| io_err(&stamp, e))?;
    }
    let mut s = demo::hardware(None, 0.25, 32);
    s.name = NAME.into();
    s.passes = Passes::BEAUTY;
    s.swing.clear();
    let t0 = Instant::now();
    let r = s.render(paths, &out)?;
    let secs = t0.elapsed().as_secs_f32();
    let log = paths.scratch.join("blender").join(format!("hero_{NAME}.log"));
    let text = std::fs::read_to_string(&log).map_err(|e| io_err(&log, e))?;
    let device = text
        .lines()
        .find_map(|l| l.strip_prefix("[forge] device "))
        .map_or("unknown", |l| l.split_whitespace().next().unwrap_or("unknown"))
        .to_owned();
    let plate = r
        .beauty
        .first()
        .ok_or_else(|| tool_err("hero-smoke", "no beauty plate"))?;
    let im = img::load(plate)?;
    let st = plate_stats(&im);
    println!("  blender: {}", paths.blender.display());
    println!("  device: {device} (Cycles; the denoiser follows it: OptiX on GPU)");
    println!("  plate: {} ({}x{}), {st}", plate.display(), im.w, im.h);
    println!("  time: {secs:.1} s for the render job, Blender start-up included");
    if device != "GPU" && !cpu_ok {
        return Err(tool_err(
            "hero-smoke",
            format!("Cycles fell back to {device}; log {}", log.display()),
        ));
    }
    if let Some(why) = st.fault() {
        return Err(tool_err("hero-smoke", why));
    }
    println!("hero-smoke: ok");
    Ok(())
}

/// The proof renders (`asset-forge hero-proof <name> <out_dir>`), 256 samples, the hero rig: five
/// cookbook materials, each on the part it is made for, 4096 × 4096, rest key; and the machined edge,
/// 512 px of a dash at 4x under all three light keys ([`SWUNG`]); and the lens set, unlit under the
/// three keys and as a light pass ([`LENSES`]); three hands with the light from three sides
/// ([`HANDS`]); a dial with cut and raised lettering ([`LETTERS`]); and the ready parts of the film put
/// together ([`super::film_proof`]), the picture to lay beside the film.
pub const PROOFS: [&str; 10] = [
    "polished_bezel",
    "sunray_dial",
    "knurled_crown",
    "sapphire_crystal",
    "led_cap",
    SWUNG,
    LENSES,
    HANDS,
    LETTERS,
    super::film_proof::NAME,
];

/// The proof that is also rendered at both swing keys: an edge has to be judged as the light moves.
const SWUNG: &str = "machined_edge";

/// The proof with a light pass: one lamp group for each kind of glass.
const LENSES: &str = "lens_set";

/// The proof whose light goes round: a hand's flanks have to swap.
const HANDS: &str = "hand_set";

/// The proof of lettering that is in the metal.
const LETTERS: &str = "lettering";

/// Local px across the proof frame; the output is 4096 px, so 4 output px per local px.
const PROOF_SPAN: f32 = 1024.0;

/// Builds proof scene `name` and a one-line description of its recipe.
fn proof_scene(name: &str) -> Option<(super::Scene, &'static str)> {
    use super::frame::Frame;
    use super::geom::{BezelSpec, Profile};
    use super::mat::{self, metal};
    use super::part::Part;
    let fr = Frame::square(0.0, 0.0, PROOF_SPAN).scaled(4096.0 / PROOF_SPAN);
    let c = [0.0, 0.0];
    let (s, recipe) = match name {
        "polished_bezel" => {
            let mut s = super::Scene::new(name, fr);
            // The top is crowned so its reflection of the strip rolls off either side.
            dark_studio(&mut s);
            s.add(Part::face("well", c, 0.0, 332.0, mat::piano_black()));
            let p = mat::polished(metal::STEEL).named("steel_polished");
            let crowned = Profile::new()
                .sharp(330.0, -48.0, 2)
                .round(330.0, 48.0, 0, 2.0)
                .round(352.0, 66.0, 1, 2.0)
                .round(372.0, 73.0, 1, 3.0)
                .round(394.0, 76.0, 1, 3.0)
                .round(416.0, 73.0, 1, 3.0)
                .round(436.0, 64.0, 3, 2.0)
                .round(450.0, 46.0, 2, 2.0)
                .sharp(450.0, -48.0, 2)
                .build();
            s.add(Part::lathe(
                "bezel",
                c,
                0.0,
                crowned,
                vec![p.clone(), p.clone(), p.clone(), p],
            ));
            (s, "mat::polished(metal::STEEL) on a lathe bezel r 330-450 with a crowned top (12 px rise) and 45 deg chamfers, over a piano-black well; hero rig with its overhead sky narrowed to a strip (dark studio)")
        }
        "sunray_dial" => {
            let mut s = super::Scene::new(name, fr);
            dark_studio(&mut s);
            let steel = mat::polished(metal::STEEL).named("steel_polished");
            s.add(Part::face("dial", c, 0.0, 452.0, mat::sunray([0.30, 0.31, 0.33])));
            s.add(Part::ring("rehaut", c, 0.0, 452.0, 482.0, 6.0, steel.clone()));
            // A real sunray dial has a hub over the centre, where the radial grain converges.
            s.add(Part::dome("hub", c, 0.0, 26.0, 14.0, 4.0, [steel.clone(), steel]));
            (
                s,
                "mat::sunray([0.30, 0.31, 0.33]) on Part::face r 452, a polished steel ring 452-482 px and a polished hub r 26 over the centre; hero rig with its overhead sky narrowed to a strip (dark studio)",
            )
        }
        "knurled_crown" => {
            let mut s = super::Scene::new(name, fr.persp(85.0, 38.0));
            // Dark studio and a domed cap: a flat mirror cap showed the key softbox as one flat
            // grey patch (Asset check A10, 2026-12-09); a dome shrinks it to a highlight.
            dark_studio(&mut s);
            let crown = Profile::new()
                .sharp(0.0, 166.0, 0)
                .round(70.0, 164.0, 0, 6.0)
                .round(140.0, 158.0, 0, 6.0)
                .round(200.0, 150.0, 0, 6.0)
                .round(230.0, 136.0, 1, 4.0)
                .round(360.0, 40.0, 1, 4.0)
                .round(372.0, 20.0, 2, 3.0)
                .sharp(372.0, -10.0, 2)
                .build();
            s.add(Part::lathe(
                "crown",
                c,
                0.0,
                crown,
                vec![
                    mat::polished(metal::TITANIUM).named("ti_polished"),
                    mat::knurled(metal::TITANIUM, 12.0, false),
                    mat::brushed(metal::GUNMETAL),
                ],
            ));
            s.add(Part::face("plinth", c, -10.0, 470.0, mat::piano_black()));
            (s, "mat::knurled(metal::TITANIUM, 12 px, diamond) on the conical flank of a lathe crown (r 372, h 150), domed polished titanium cap, 85 mm lens tilted 38 deg; hero rig with its overhead sky narrowed to a strip (dark studio)")
        }
        "sapphire_crystal" => {
            let mut s = super::Scene::new(name, fr);
            // A black dial with thin light rings (OLED black, under the static cap): the rings
            // show the dome's magnification and the edge refraction; the dark studio keeps
            // the crystal's reflection to one band.
            dark_studio(&mut s);
            s.add(Part::face(
                "card",
                c,
                0.0,
                440.0,
                mat::matte([0.012, 0.012, 0.013]).named("dial_black"),
            ));
            for (i, (r0, r1)) in [
                (60.0, 66.0),
                (130.0, 136.0),
                (200.0, 206.0),
                (270.0, 276.0),
                (340.0, 346.0),
                (372.0, 375.0),
            ]
            .into_iter()
            .enumerate()
            {
                s.add(Part::ring(
                    &format!("band{i}"),
                    c,
                    0.0,
                    r0,
                    r1,
                    0.6,
                    mat::ink([0.32, 0.32, 0.31]).named("print_grey"),
                ));
            }
            s.add(Part::crystal("crystal", c, 6.0, 400.0, 24.0, 34.0, mat::sapphire()));
            let p = mat::polished(metal::STEEL).named("steel_polished");
            s.add(Part::bezel(
                "bezel",
                c,
                0.0,
                BezelSpec::ring(400.0, 60.0),
                [p.clone(), p.clone(), p.clone(), p],
            ));
            (s, "mat::sapphire() (IOR 1.77, 120 nm AR film) as Part::crystal r 400, 24 px thick, 34 px dome, over a matte black dial printed with six thin grey rings so the magnification and edge refraction show, in a polished steel bezel; hero rig with its overhead sky narrowed to a strip (dark studio)")
        }
        "led_cap" => {
            let mut s = super::Scene::new(name, fr);
            s.add(Part::face("well", c, 0.0, 470.0, mat::piano_black()));
            s.add(Part::dome(
                "cap",
                c,
                0.0,
                300.0,
                130.0,
                34.0,
                [
                    mat::led_cap([0.9, 0.06, 0.02], 3.0),
                    mat::polished(metal::CHROME).named("chrome_polished"),
                ],
            ));
            s.add(Part::ring("housing", c, 0.0, 300.0, 380.0, 40.0, mat::machined_alu()));
            (s, "mat::led_cap([0.9, 0.06, 0.02], glow 3.0) (PMMA IOR 1.49) on Part::dome r 300, h 130, chrome collar, machined aluminium housing, piano-black well")
        }
        SWUNG => (machined_edge().ok()?, "Part::machined with a traced opening (EdgeSpec::opening 10 px), a rolled border and a 4 px crown in satin aluminium [0.84, 0.88, 0.95] at 0.30 (ledge brushed at 0.34, walls matte black); Part::rim r 74-98 with a polished lip at 0.15 round a dark dial; a 5 px screen frame with EdgeSpec::lip at 0.20; Rig::hero with Rig::surround at -3 stops"),
        LENSES => (lens_proof(false).ok()?, "LensSpec::new in one Plate, a row each of smoked (r 20, 84x22 bar, hexagon 24), clear over a reflector (r 24, 76x28 pill, hexagon 24) and stone lenses (ruby r 16, sapphire drop, emerald r 9), domes 0.3 of the half width, seats 0.4 of it (10 px at most), in satin aluminium at 0.30; Rig::hero with Rig::surround at -4.5 stops; light/ is the light pass, a channel per row"),
        HANDS => (hand_proof().ok()?, "HandSpec three times on a dark spun dial: a needle 180 px long and 9 wide with a painted tip, an open baton 200 px long and 14 wide with a lume inlay, and a dauphine 170 px long and 18 wide in polished steel; hand::studio at -3 stops, the light at -135, -45 and 45 deg (beauty_0 to beauty_2)"),
        LETTERS => (letter_proof().ok()?, "A plate of 272 px in satin aluminium (0.30) with Barlow Semi Condensed 600: a scale of 41 ticks and seven numerals of 17 px and a word of 11 px on the ring, all cut with Cut::Vee(1.1); a word of 30 px raised by 1.6 px in polished steel; a second plate with a word of 15 px cut with Cut::Flat(0.7) and filled with white enamel; Rig::hero with Rig::surround at -3 stops"),
        _ => return None,
    };
    Some((s, recipe))
}

/// The machined edge on the three parts that need it: an opening milled into a casting, a round
/// rim, and the thin frame of a screen, at their real size on a dash (512 px of it).
fn machined_edge() -> Result<super::Scene> {
    use super::edge::{EdgeSpec, Plate, Rim};
    use super::frame::Frame;
    use super::geom::Outline;
    use super::mat::{self, metal};
    use super::part::Part;
    use super::rig::{Rig, SWING};
    const SPAN: f32 = 512.0;
    let mut s = super::Scene::new(SWUNG, Frame::square(0.0, 0.0, SPAN).scaled(4.0));
    s.rig = Rig::hero(SPAN, SWING[0]).surround(SPAN);
    s.rig.exposure = -3.0;
    let satin = mat::machined_alu()
        .color([0.84, 0.88, 0.95])
        .rough(0.3)
        .named("edge_satin");
    let ledge = mat::brushed([0.16, 0.165, 0.18]).rough(0.34).named("edge_ledge");
    let wall = mat::matte([0.012, 0.012, 0.014]).named("edge_wall");
    let polish = mat::polished(metal::ALUMINIUM).rough(0.15).named("edge_polish");
    let frame = mat::machined_alu().rough(0.2).named("edge_frame");
    let glass = mat::piano_black().named("edge_glass");
    // The left upper opening of the Bugatti Tourbillon's cluster, traced on the press photo.
    let opening = Outline::rounded(
        &[
            [-186.0, -112.0],
            [-92.0, -158.0],
            [-58.0, -138.0],
            [-84.0, -18.0],
            [-202.0, -80.0],
        ],
        9.0,
    );
    let (dial, r) = ([104.0, -84.0], 92.0);
    let round = Outline::closed(
        (0..180)
            .map(|k| {
                let a = (2.0 * k as f32).to_radians();
                [dial[0] + r * a.cos(), dial[1] + r * a.sin()]
            })
            .collect(),
    );
    let screen = |grow: f32| Outline::rrect(0.0, 116.0, 340.0 + grow, 120.0 + grow, 14.0 + 0.5 * grow, 16);
    let plate = Plate::new(Outline::rrect(0.0, 0.0, 476.0, 430.0, 44.0, 24), 20.0)
        .opening(opening, EdgeSpec::opening(10.0))
        .opening(round, EdgeSpec::rolled(2.0))
        .opening(screen(8.0), EdgeSpec::rolled(3.0));
    s.add(Part::machined(
        "casting",
        0.0,
        &plate,
        &[satin.clone(), ledge.clone(), satin.clone(), wall.clone(), satin.clone()],
    )?);
    s.add(Part::rim(
        "rim",
        dial,
        16.0,
        Rim::new(74.0, 98.0),
        [polish.clone(), ledge.clone(), polish.clone(), wall.clone(), satin],
    ));
    s.add(Part::face(
        "dial",
        dial,
        4.0,
        90.0,
        mat::spun([0.085, 0.086, 0.092]).rough(0.42),
    ));
    s.add(Part::extrude("screen", screen(0.0), 0.0, 14.0, 0.3, glass));
    let ring = Plate::new(screen(0.0), 18.0)
        .border(EdgeSpec::lip())
        .opening(screen(-10.0), EdgeSpec::lip())
        .crowned(0.0, 0.0);
    s.add(Part::machined(
        "frame",
        0.0,
        &ring,
        &[frame.clone(), ledge, frame.clone(), wall, frame],
    )?);
    Ok(s)
}

/// Three shapes of each kind of glass in one plate, at their real size on a dash (384 px of it).
/// Each kind is a lamp group, lit when `lit`.
fn lens_proof(lit: bool) -> Result<super::Scene> {
    use super::edge::Plate;
    use super::frame::Frame;
    use super::geom::Outline;
    use super::lens::{channel, Form, Glass, LensSpec, OFF};
    use super::mat;
    use super::part::Part;
    use super::rig::{Rig, SWING};
    const SPAN: f32 = 384.0;
    let bar = |w, h, corner| Form::Rect { w, h, corner };
    let rows = [
        [
            (Form::Round(20.0), Glass::Smoked),
            (bar(84.0, 22.0, 8.0), Glass::Smoked),
            (Form::Hex(24.0), Glass::Smoked),
        ],
        [
            (Form::Round(24.0), Glass::Clear),
            (bar(76.0, 28.0, 14.0), Glass::Clear),
            (Form::Hex(24.0), Glass::Clear),
        ],
        [
            (Form::Round(16.0), Glass::Stone([0.42, 0.012, 0.02])),
            (Form::Drop { r: 16.0, len: 36.0 }, Glass::Stone([0.02, 0.06, 0.42])),
            (Form::Round(9.0), Glass::Stone([0.02, 0.3, 0.08])),
        ],
    ];
    let mut s = super::Scene::new(LENSES, Frame::square(0.0, 0.0, SPAN).scaled(4.0));
    s.rig = Rig::hero(SPAN, SWING[0]).surround(SPAN);
    s.rig.exposure = -4.5;
    let satin = mat::machined_alu()
        .color([0.84, 0.88, 0.95])
        .rough(0.3)
        .named("lens_satin");
    let ledge = mat::brushed([0.16, 0.165, 0.18]).rough(0.34).named("lens_ledge");
    let wall = mat::matte([0.012, 0.012, 0.014]).named("lens_wall");
    let mut plate = Plate::new(Outline::rrect(0.0, 0.0, 360.0, 336.0, 30.0, 16), 20.0);
    let mut glass = Vec::new();
    for (group, row) in rows.iter().enumerate() {
        for (k, &(form, kind)) in row.iter().enumerate() {
            let at = [(k as f32 - 1.0) * 116.0, (group as f32 - 1.0) * 104.0];
            let l = LensSpec::new(form, kind);
            plate = plate.opening(l.hole(at), l.seat);
            let light = if lit { channel(group, 0) } else { OFF };
            glass.extend(l.parts(&format!("lens_{group}{k}"), at, 20.0, light));
        }
    }
    s.add(Part::machined(
        "plate",
        0.0,
        &plate,
        &[satin.clone(), ledge, satin.clone(), wall, satin],
    )?);
    for p in glass {
        s.add(p);
    }
    Ok(s)
}

/// Lettering the three ways it is made: cut by a graver, raised, and etched and filled.
fn letter_proof() -> Result<super::Scene> {
    use super::edge::Plate;
    use super::frame::Frame;
    use super::geom::Outline;
    use super::lettering::{Cut, Dial, Face, Mark};
    use super::mat::{self, metal};
    use super::part::Part;
    use super::rig::{Rig, SWING};
    let mut s = super::Scene::new(LETTERS, Frame::rect(-136.0, -136.0, 272.0, 272.0).scaled(4.0));
    s.rig = Rig::hero(272.0, SWING[0]).surround(272.0);
    s.rig.exposure = -3.0;
    let face = Face::new("Barlow Semi Condensed", 600)?.spaced(0.04);
    let dial = Dial {
        at: [0.0, 10.0],
        from: -120.0,
        to: 120.0,
    };
    let mut marks = Vec::new();
    for (k, tick) in dial.ticks([108.0, 116.0], 1.6, 40).into_iter().enumerate() {
        marks.push(if k % 10 == 0 {
            let share = k as f32 / 40.0;
            Mark::line(dial.point(share, 102.0), dial.point(share, 116.0), 2.4)
        } else {
            tick
        });
    }
    marks.extend(dial.numerals(86.0, 17.0, &["0", "50", "100", "150", "200", "250", "300"]));
    marks.push(Mark::ring("CRAFTED", dial.at, 110.0, 180.0, 11.0));
    let plate =
        Plate::new(Outline::rrect(0.0, 0.0, 268.0, 268.0, 22.0, 12), 12.0).engraved(face.draw(&marks)?, Cut::Vee(1.1));
    let satin = mat::machined_alu()
        .color([0.84, 0.88, 0.95])
        .rough(0.3)
        .named("letter_satin");
    let wall = mat::matte([0.004, 0.004, 0.005]);
    let bands = |ink: mat::Mat| {
        [
            satin.clone(),
            satin.clone(),
            satin.clone(),
            wall.clone(),
            satin.clone(),
            ink,
        ]
    };
    s.add(Part::machined(
        "plate",
        0.0,
        &plate,
        &bands(satin.clone().rough(0.2).named("letter_cut")),
    )?);
    let raised = face.draw(&[Mark::word("KM/H", [0.0, 0.0], 30.0)])?;
    s.add(Part::mesh(
        "raised",
        [0.0, 0.0],
        0.0,
        raised.raised(|x, y| plate.face(x, y), 1.6, 0.5),
        vec![mat::polished(metal::STEEL).rough(0.12).named("letter_steel")],
    ));
    let tag = Plate::new(Outline::rrect(0.0, 42.0, 78.0, 26.0, 6.0, 8), 19.0)
        .crowned(0.0, 0.0)
        .engraved(face.draw(&[Mark::word("1/250", [0.0, 42.0], 15.0)])?, Cut::Flat(0.7));
    s.add(Part::machined(
        "tag",
        0.0,
        &tag,
        &bands(mat::enamel([0.85, 0.85, 0.82]).named("letter_paint")),
    )?);
    Ok(s)
}

/// Three hands side by side on a dark dial, at their real size (272 px of it).
fn hand_proof() -> Result<super::Scene> {
    use super::frame::Frame;
    use super::geom::Outline;
    use super::hand::{studio, HandSpec};
    use super::mat::{self, metal};
    use super::part::Part;
    use super::rig::SWING;
    let satin = mat::machined_alu().rough(0.2).named("hand_satin");
    let steel = mat::polished(metal::STEEL).rough(0.12).named("hand_steel");
    let dark = mat::spun([0.05, 0.05, 0.055]).rough(0.3).named("hand_cap");
    let needle = HandSpec {
        tip_colour: Some((150.0, [0.62, 0.02, 0.01])),
        cap: dark.clone(),
        ..HandSpec::new(180.0, 9.0, satin.clone())
    };
    let baton = HandSpec {
        from: 60.0,
        slot: Some([90.0, 150.0, 4.0]),
        inlay: Some(mat::lume([0.9, 0.88, 0.78], 0.0)),
        cap: dark,
        ..HandSpec::new(200.0, 14.0, satin)
    };
    let dauphine = HandSpec::new(170.0, 18.0, steel);
    let frame = Frame::rect(-136.0, -220.0, 272.0, 272.0);
    let mut s = super::Scene::new(HANDS, frame.scaled(4.0));
    s.rig = studio(272.0, SWING[0]).at(0.0, -84.0, 0.0);
    s.swing = vec![SWING[0] + 90.0, SWING[0] + 180.0];
    s.add(Part::extrude(
        "dial",
        Outline::rrect(0.0, -84.0, 268.0, 268.0, 12.0, 8),
        -2.0,
        2.0,
        0.0,
        mat::matte([0.02, 0.02, 0.022]),
    ));
    for (k, (name, h)) in [("needle", needle), ("baton", baton), ("dauphine", dauphine)]
        .iter()
        .enumerate()
    {
        for mut p in h.parts(name, 5.0)? {
            p.at[0] += (k as f32 - 1.0) * 84.0;
            s.add(p);
        }
    }
    Ok(s)
}

/// Renders proof `name` into `<out_dir>/<name>/`, copies the plate to `<out_dir>/<name>.png`
/// and writes `<out_dir>/<name>.txt` with recipe, seed, device, time and plate stats.
pub fn proof(paths: &Paths, name: &str, out_dir: &std::path::Path) -> Result<()> {
    if name == super::film_proof::NAME {
        return super::film_proof::render(paths, out_dir);
    }
    let (mut s, recipe) = proof_scene(name).ok_or_else(|| {
        tool_err(
            "hero-proof",
            format!("unknown proof {name}; one of {}", PROOFS.join(", ")),
        )
    })?;
    s.samples = 256;
    s.passes = Passes {
        swing: [SWUNG, LENSES, HANDS, LETTERS].contains(&name),
        ..Passes::BEAUTY
    };
    if !s.passes.swing {
        s.swing.clear();
    }
    let dir = out_dir.join(name);
    std::fs::create_dir_all(&dir).map_err(|e| io_err(&dir, e))?;
    let stamp = dir.join(".fp");
    if stamp.is_file() {
        std::fs::remove_file(&stamp).map_err(|e| io_err(&stamp, e))?;
    }
    let t0 = Instant::now();
    let r = s.render(paths, &dir)?;
    let secs = t0.elapsed().as_secs_f32();
    if name == LENSES {
        let light = lens_proof(true)?.light_pass().render(paths, &dir.join("light"))?;
        if let Some(path) = &light.emission {
            for (group, im) in img::split_groups(&img::load(path)?).iter().enumerate() {
                img::save_png(im, &dir.join(format!("light_{group}.png")), true, true)?;
            }
        }
    }
    let log = paths.scratch.join("blender").join(format!("hero_{name}.log"));
    let text = std::fs::read_to_string(&log).map_err(|e| io_err(&log, e))?;
    let device = text
        .lines()
        .find_map(|l| l.strip_prefix("[forge] device "))
        .map_or("unknown", |l| l.split_whitespace().next().unwrap_or("unknown"))
        .to_owned();
    let version = text
        .lines()
        .find(|l| l.starts_with("Blender "))
        .unwrap_or("Blender ?")
        .to_owned();
    let plate = r
        .beauty
        .first()
        .ok_or_else(|| tool_err("hero-proof", "no beauty plate"))?;
    let im = img::load(plate)?;
    let st = plate_stats(&im);
    if device != "GPU" {
        return Err(tool_err(
            "hero-proof",
            format!("Cycles ran on {device}; log {}", log.display()),
        ));
    }
    let png = out_dir.join(format!("{name}.png"));
    std::fs::copy(plate, &png).map_err(|e| io_err(&png, e))?;
    let (rx, ry) = s.frame.resolution();
    let info = format!(
        "name: {name}\nrecipe: tools/asset-forge/src/hero/smoke.rs proof_scene(\"{name}\"): {recipe}\nrig: Rig::hero, {}\nsize: {rx} x {ry}, 16-bit RGBA PNG, straight alpha, sRGB, Standard view\nsamples: {} (fixed, OptiX denoise)\nseed: 0 (Cycles seed from the forge prelude; hero scenes pass none)\nversion: {version}\ndevice: {device} (OptiX)\nrender time: {secs:.1} s (Blender start-up included)\nplate: {st}\n",
        if s.passes.swing {
            "rest key -135 deg (beauty_0), swing keys -160 and -110 deg (beauty_1, beauty_2)"
        } else {
            "rest key -135 deg, no swing"
        },
        s.samples
    );
    let txt = out_dir.join(format!("{name}.txt"));
    std::fs::write(&txt, &info).map_err(|e| io_err(&txt, e))?;
    print!("{info}");
    Ok(())
}

/// A dark studio for mirror and sunray faces: the hero rig's broad overhead sky becomes a
/// narrow strip at the same place. A flat polished face, a clear coat or a sunray dial mirrors
/// the broad sky as one even grey (Asset check A2/A10, 2026-12-09); a strip gives one bright
/// band that rolls off into black, which is how a studio shows a mirror.
fn dark_studio(s: &mut super::Scene) {
    for l in &mut s.rig.lights {
        if l.name == "sky" {
            l.size = [l.size[0], l.size[0] * 0.07];
            l.strip = true;
            l.power = 0.05;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_proof_builds_its_scene() {
        for name in PROOFS.iter().filter(|n| **n != super::super::film_proof::NAME) {
            let (s, _) = proof_scene(name).unwrap_or_else(|| panic!("{name}"));
            super::super::sound(name, &s.to_json(std::path::Path::new("out"))).unwrap();
        }
        assert!(proof_scene("no_such_proof").is_none());
        let light = lens_proof(true).unwrap().light_pass();
        assert_eq!(light.parts.len(), lens_proof(false).unwrap().parts.len());
    }
}
