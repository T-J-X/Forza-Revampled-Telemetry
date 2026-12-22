//! The example of [`super::film`]: one small cluster out of the ready parts. A dial well with a hand over
//! an open gear train, a round screen in its frame, a plain dial, three lamps, two knobs and four milled
//! windows, all in one lit scene.
//!
//! `asset-forge hero-proof film <out_dir>` renders it once (the plate, its print, the lamp's light and
//! the frame's shadow on the picture), puts the layers together the way the kit does, and writes
//! `film.png` at 1:1. That is the picture to lay beside the film.
use super::edge::{EdgeSpec, Plate};
use super::film::{lacquer, print, Metals, Screen, Well, HOUSING};
use super::frame::Frame;
use super::gate::{self, Level};
use super::geom::Outline;
use super::hand::HandSpec;
use super::lens::{channel, Form, Glass, LensSpec, OFF};
use super::lettering::{Cut, Dial, Face, Mark};
use super::mat;
use super::part::Part;
use super::rig::{Rig, FILM_STOPS};
use super::ship::{finish, roll_off};
use super::{Passes, Scene};
use crate::error::{io_err, tool_err, Result};
use crate::img::{self, Img};
use crate::paths::Paths;
use std::f32::consts::{PI, TAU};
use std::path::Path;

/// Its name on the command line.
pub(super) const NAME: &str = "film";
/// The main dial's centre and recess, and the radius of the metal round it.
const DIAL: [f32; 2] = [0.0, 0.0];
const RECESS: f32 = 205.0;
const RING: f32 = 268.0;
/// The two pods: centre of the right one (the left mirrors it), and the metal round them.
const POD: [f32; 2] = [440.0, 62.0];
const POD_RING: f32 = 162.0;
/// Radius of the picture on the left, and of the plain dial's recess on the right.
const PICTURE: f32 = 112.0;
const SMALL: f32 = 124.0;
/// The lamps' places round the dial's foot (degrees clockwise from 12); the middle one is lit.
const LAMPS: [f32; 3] = [170.0, 180.0, 190.0];
const LIT: usize = 1;
/// Where the hand stands (degrees clockwise from 12).
const HAND: f32 = 38.0;
const SMALL_HAND: f32 = -52.0;
/// The plate is rendered at the film's own exposure. Where that is more than the caps allow, the finished
/// master is lit down, as [`super::ship::Ship::gain`] does it.
const STOPS: f32 = FILM_STOPS + 1.5;
/// How much brighter the print is: white lacquer then stands at 0.65, static print's own limit is 0.75.
const PRINT: f32 = 1.9;
/// The stones' colour, and their light: they glow a little by themselves, as in the film.
const RUBY: [f32; 3] = [0.42, 0.004, 0.022];
const GLOW: f32 = 0.5;
/// The parts that are print.
const PRINTED: [&str; 11] = [
    "numerals",
    "numerals_red",
    "ticks",
    "ticks_long",
    "ticks_red",
    "ticks_red_long",
    "small",
    "unit",
    "oil_numerals",
    "oil_ticks",
    "oil_unit",
];

/// The point `r` px from `at` at `deg` (clockwise from 12).
fn polar(at: [f32; 2], r: f32, deg: f32) -> [f32; 2] {
    let (s, c) = deg.to_radians().sin_cos();
    [at[0] + r * s, at[1] - r * c]
}

/// The direction from the dial to the right pod, and how far that is.
fn arm() -> ([f32; 2], f32) {
    let h = POD[0].hypot(POD[1]);
    ([POD[0] / h, POD[1] / h], h)
}

/// The point `along` px down the arm to a pod and `across` px off it (down), on the `side` -1 or 1.
fn on_arm(along: f32, across: f32, side: f32) -> [f32; 2] {
    let ([x, y], _) = arm();
    [side * (along * x - across * y), along * y + across * x]
}

/// The housing's outline: arcs round the three dials, and the straight lines that touch two of them.
fn hull() -> Outline {
    let ([x, y], h) = arm();
    // A line that touches two rings leaves both at the same angle off the arm between them.
    let (tilt, open) = (y.atan2(x), ((RING - POD_RING) / h).acos());
    let arc = |at: [f32; 2], r: f32, from: f32, to: f32| {
        let n = (r * (to - from) / 5.0).ceil() as usize;
        (0..=n).map(move |k| {
            let (s, c) = (from + (to - from) * k as f32 / n as f32).sin_cos();
            [at[0] + r * c, at[1] + r * s]
        })
    };
    let (right, left) = ([tilt - open, tilt + open], [PI - tilt - open, PI - tilt + open]);
    let border = arc(POD, POD_RING, right[0], right[1])
        .chain(arc(DIAL, RING, right[1], left[0]))
        .chain(arc([-POD[0], POD[1]], POD_RING, left[0], left[1]))
        .chain(arc(DIAL, RING, left[1], right[0] + TAU));
    Outline::closed(border.collect())
}

/// A window between two radii round `at`, `half` degrees to either side of `deg`.
fn sector(at: [f32; 2], [near, far]: [f32; 2], deg: f32, half: f32, round: f32) -> Outline {
    let arc = |r: f32, from: f32, to: f32| {
        (0..=12).map(move |k| {
            let a = (deg + from + (to - from) * k as f32 / 12.0).to_radians();
            [at[0] + r * a.sin(), at[1] - r * a.cos()]
        })
    };
    let corners: Vec<[f32; 2]> = arc(far, -half, half).chain(arc(near, half, -half)).collect();
    Outline::rounded(&corners, round)
}

/// A telltale lamp: round, behind smoked glass.
fn lamp() -> LensSpec {
    LensSpec::new(Form::Round(9.0), Glass::Smoked)
}

/// Stone number `k` on the bridge.
fn ruby(m: &Metals, k: usize, light: f32) -> Vec<Part> {
    let at = polar(DIAL, 54.0, 90.0 * k as f32);
    m.stone(&format!("ruby_{k}"), at, 14.0, 6.2, RUBY, light)
}

/// The same scene with the middle lamp on, for the light pass. The stones' own glow is in the plate
/// already, so here they are dark.
fn switched_on(s: &Scene) -> Scene {
    let mut s = s.clone();
    let m = Metals::aluminium();
    let dark = (0..4).flat_map(|k| ruby(&m, k, 0.0));
    let at = polar(DIAL, 243.0, LAMPS[LIT]);
    let lamp = lamp().parts(&format!("lamp_{LIT}"), at, HOUSING, channel(0, 0));
    for lit in lamp.into_iter().chain(dark) {
        for p in s.parts.iter_mut().filter(|p| p.name == lit.name) {
            p.clone_from(&lit);
        }
    }
    s
}

/// The scene, every lamp off.
pub(super) fn scene() -> Result<Scene> {
    let m = Metals::aluminium();
    let words = Face::new("Barlow Semi Condensed", 600)?.spaced(0.02);
    let mut s = Scene::new("film_example", Frame::rect(-620.0, -288.0, 1240.0, 576.0).scaled(2.0));
    s.rig = Rig::film(1240.0);
    s.rig.exposure = STOPS;
    s.eye = Some([0.0, -40.0, 1300.0]);
    s.passes = Passes::BEAUTY;
    s.swing.clear();

    // The housing: a crisp lip round each dial, the screen's seat, four milled windows, three lamps, and
    // the maker's words on the ring.
    let left = [-POD[0], POD[1]];
    let (dial, bar) = (Well::open(RECESS), Well::closed(SMALL));
    let screen = Screen::new(Form::Round(PICTURE));
    let lamp = lamp();
    let mut plate = Plate::new(hull(), HOUSING)
        .domed(4.0, 30.0)
        .border(EdgeSpec::railed())
        .opening(Outline::circle(DIAL, RECESS), EdgeSpec::opening(10.0))
        .opening(Outline::circle(POD, SMALL), EdgeSpec::opening(8.0))
        .opening(screen.hole(left), EdgeSpec::rolled(1.4));
    for side in [-1.0, 1.0] {
        for down in [-1.0, 1.0] {
            let corners = [[270.0, 80.0], [200.0, 188.0], [364.0, 150.0]];
            let window = corners.map(|[t, s]| on_arm(t, s * down, side));
            plate = plate.opening(Outline::rounded(&window, 14.0), EdgeSpec::opening(10.0));
        }
    }
    for deg in LAMPS {
        plate = plate.opening(lamp.hole(polar(DIAL, 243.0, deg)), lamp.seat);
    }
    let motto = words.draw(&[Mark::ring("CRAFTED BY TJX", DIAL, 240.0, 0.0, 17.0)])?;
    s.add(m.shell("housing", &plate.engraved(motto, Cut::Milled(1.4)))?);
    for (k, deg) in LAMPS.into_iter().enumerate() {
        let at = polar(DIAL, 243.0, deg);
        s.parts.extend(lamp.parts(&format!("lamp_{k}"), at, HOUSING, OFF));
    }
    for (side, name) in [(-1.0, "left"), (1.0, "right")] {
        let at = on_arm(268.0, 0.0, side);
        s.parts
            .extend(m.knob(&format!("knob_{name}"), at, HOUSING + 4.0, 19.0, 13.0, 24.0 * side));
        for (k, deg) in [28.0, 90.0, 152.0].into_iter().enumerate() {
            let at = polar([side * POD[0], POD[1]], 143.0, side * deg);
            s.parts
                .extend(m.screw(&format!("screw_{name}_{k}"), at, HOUSING + 0.6, 4.4, 31.0 * k as f32));
        }
    }
    s.parts.extend(screen.parts("info", left, &m)?);

    // The dial: wheels deep in the gap, the rings, and a bridge with four stones over the open middle.
    for (k, (deg, r, size)) in [
        (24.0, 0.64, 25.0),
        (78.0, 0.62, 21.0),
        (122.0, 0.65, 26.0),
        (233.0, 0.63, 22.0),
        (290.0, 0.65, 25.0),
        (338.0, 0.62, 20.0),
        (45.0, 0.27, 33.0),
        (135.0, 0.28, 30.0),
        (225.0, 0.27, 34.0),
        (315.0, 0.28, 31.0),
    ]
    .into_iter()
    .enumerate()
    {
        let z = 1.0 + (k % 2) as f32 * 2.0;
        let spokes = 4 + k % 2;
        s.add(m.wheel(
            &format!("wheel_{k}"),
            polar(DIAL, r * RECESS, deg),
            z,
            size,
            spokes,
            deg,
        )?);
    }
    s.parts.extend(dial.parts("dial", DIAL, &m));
    let mut bridge = Plate::new(Outline::circle(DIAL, 0.45 * RECESS), 5.0).crowned(0.0, 0.0);
    for k in 0..4 {
        let window = sector(DIAL, [27.0, 78.0], 45.0 + 90.0 * k as f32, 31.0, 7.0);
        bridge = bridge.opening(window, EdgeSpec::rolled(1.8));
    }
    let [_, ledge, _, wall, _] = m.slots();
    s.add(Part::machined(
        "bridge",
        9.0,
        &bridge.border(EdgeSpec::rolled(1.0)),
        &[m.edge.clone(), ledge, m.edge.clone(), wall, m.bridge.clone()],
    )?);
    for k in 0..4 {
        s.parts.extend(ruby(&m, k, GLOW));
    }

    // Four tabs hold the inner ring, each with its screw.
    for k in 0..4 {
        let deg = 45.0 + 90.0 * k as f32;
        let tab = Plate::new(sector(DIAL, [0.545 * RECESS, 0.70 * RECESS], deg, 5.6, 2.5), 5.0)
            .border(EdgeSpec::rolled(1.0))
            .crowned(0.0, 0.0);
        let [_, ledge, _, wall, _] = m.slots();
        s.add(Part::machined(
            &format!("tab_{k}"),
            16.0,
            &tab,
            &[m.edge.clone(), ledge, m.edge.clone(), wall, m.bridge.clone()],
        )?);
        s.parts.extend(m.screw(
            &format!("tab_screw_{k}"),
            polar(DIAL, 0.635 * RECESS, deg),
            21.0,
            4.2,
            17.0 * k as f32,
        ));
    }

    // Two scales that stand on their rings.
    let scale = Dial {
        at: DIAL,
        from: -135.0,
        to: 135.0,
    };
    let red = mat::enamel([0.60, 0.012, 0.010]).named("red_lacquer");
    let mid = 0.5 * (dial.numbers[0] + dial.numbers[1]) - 1.0;
    let numerals = scale.numerals(mid, 31.0, &["0", "1", "2", "3", "4", "5", "6", "7", "8", "9"]);
    let (from, to) = (dial.ticks[0] + 1.6, dial.ticks[1] - 1.6);
    let ticks = scale.ticks([from + 3.0, to], 1.5, 45);
    let long = scale.ticks([from, to], 3.4, 9);
    let mut raise = |name: &str, marks: &[Mark], top: f32, up: f32, paint: &mat::Mat| -> Result<()> {
        s.add(print(name, &words.draw(marks)?, top, up, paint));
        Ok(())
    };
    raise("numerals", &numerals[..8], dial.numbers_top(), 2.0, &lacquer())?;
    raise("numerals_red", &numerals[8..], dial.numbers_top(), 2.0, &red)?;
    let minor: Vec<Mark> = (0..40).filter(|k| k % 5 != 0).map(|k| ticks[k].clone()).collect();
    raise("ticks", &minor, dial.ticks_top(), 0.8, &lacquer())?;
    raise("ticks_long", &long[..8], dial.ticks_top(), 0.8, &lacquer())?;
    let hot: Vec<Mark> = (40..=45).filter(|k| k % 5 != 0).map(|k| ticks[k].clone()).collect();
    raise("ticks_red", &hot, dial.ticks_top(), 0.8, &red)?;
    raise("ticks_red_long", &long[8..], dial.ticks_top(), 0.8, &red)?;
    let inner = dial.inner.map_or(0.5 * RECESS, |[a, b]| 0.5 * (a + b));
    let small = scale.numerals(inner, 16.0, &["0", "40", "80", "120", "160", "200", "240"]);
    raise("small", &small, dial.inner_top(), 0.8, &lacquer())?;
    let unit = [Mark::ring("REVS X1000", DIAL, inner, 180.0, 11.0)];
    raise("unit", &unit, dial.inner_top(), 0.5, &lacquer())?;

    // The hand over all of it, and the hub on its pivot.
    let hand = HandSpec {
        from: 30.0,
        tail: 50.0,
        width: 15.0,
        point: 2.4,
        hub: 0.0,
        ridge: 3.6,
        slot: Some([52.0, 92.0, 5.0]),
        ..HandSpec::new(0.80 * RECESS, 15.0, m.steel.clone())
    };
    for mut p in hand.parts("hand", 21.0)? {
        p.at = DIAL;
        s.add(p.rotated(HAND));
    }
    s.parts.extend(m.hub("hub", DIAL, 21.5, 14.0));

    // The plain dial on the right: a closed face, a raised ring of ticks, a slim hand.
    s.parts.extend(bar.parts("bar", POD, &m));
    let scale = Dial {
        at: POD,
        from: -120.0,
        to: 120.0,
    };
    let figures = scale.numerals(0.63 * SMALL, 23.0, &["0", "2", "4", "6", "8"]);
    s.add(print(
        "oil_numerals",
        &words.draw(&figures)?,
        bar.numbers_top(),
        1.6,
        &lacquer(),
    ));
    let (from, to) = (bar.ticks[0] + 1.8, bar.ticks[1] - 2.2);
    let mut marks = scale.ticks([from, to], 3.0, 8);
    marks.extend(
        (0..40)
            .filter(|k| k % 5 != 0)
            .map(|k| scale.ticks([from + 4.0, to], 1.3, 40)[k].clone()),
    );
    s.add(print(
        "oil_ticks",
        &words.draw(&marks)?,
        bar.ticks_top(),
        0.8,
        &lacquer(),
    ));
    let unit = [Mark::word("OIL BAR", [POD[0], POD[1] + 0.62 * SMALL], 13.0)];
    s.add(print(
        "oil_unit",
        &words.draw(&unit)?,
        bar.numbers_top(),
        0.5,
        &lacquer(),
    ));
    let hand = HandSpec {
        tail: 26.0,
        hub: 0.0,
        ..HandSpec::new(0.80 * SMALL, 9.0, m.steel.clone())
    };
    for mut p in hand.parts("bar_hand", 15.0)? {
        p.at = POD;
        s.add(p.rotated(SMALL_HAND));
    }
    s.parts.extend(m.hub("bar_hub", POD, 15.0, 10.0));
    Ok(s)
}

/// What the kit draws on the screen, in place on the whole frame.
fn picture(w: usize, h: usize) -> Result<Img> {
    let (x, y) = (0.5 * w as f32 - POD[0], 0.5 * h as f32 + POD[1]);
    let sweep = |from: f32, to: f32| {
        let ([x0, y0], [x1, y1]) = (polar([x, y], 92.0, from), polar([x, y], 92.0, to));
        format!("M{x0} {y0} A92 92 0 {} 1 {x1} {y1}", u8::from(to - from > 180.0))
    };
    let doc = format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="{w}" height="{h}"><circle cx="{x}" cy="{y}" r="{PICTURE}" fill="#000000"/><g fill="none" stroke-width="5"><path d="{}" stroke="#3a4046"/><path d="{}" stroke="#f2f4f6"/><path d="{}" stroke="#d8201c"/></g><g font-family="Barlow Semi Condensed" font-weight="600" fill="#f2f4f6" text-anchor="middle"><text x="{x}" y="{}" font-size="104">4</text><text x="{x}" y="{}" font-size="38">128</text><text x="{x}" y="{}" font-size="17" fill="#9aa3ab">mph</text></g></svg>"##,
        sweep(-125.0, 98.0),
        sweep(-125.0, 34.0),
        sweep(102.0, 125.0),
        y + 18.0,
        y + 62.0,
        y + 82.0,
    );
    let fonts = Paths::discover().assets().join("fonts");
    let tree = crate::svg::parse(doc.as_bytes(), &crate::svg::options(&[&fonts]), "the picture")?;
    crate::svg::render_into(&tree, w as u32, h as u32, 1.0, "the picture")
}

/// The plate under its print, the picture under the frame's shadow and the lamp's light, added up in
/// linear light.
fn layers(plate: &Img, print: &Img, picture: &Img, shadow: &Img, light: &Img, tint: [f32; 3]) -> Img {
    Img::from_fn(plate.w, plate.h, 4, |x, y| {
        let lin = |im: &Img, c: usize| img::srgb_decode(im.get(x, y, c)) * im.get(x, y, 3);
        let bright = 1.0 - shadow.get(x, y, 3);
        let px = |c: usize| {
            // Digits of a screen stand under the same ceiling as static print.
            let live = 0.75 * lin(picture, c) * bright;
            let still = lin(print, c) + lin(plate, c) * (1.0 - print.get(x, y, 3));
            img::srgb_encode(still + live + lin(light, 0) * tint[c])
        };
        [px(0), px(1), px(2), 1.0]
    })
}

/// Renders the example into `out_dir`.
pub(super) fn render(paths: &Paths, out_dir: &Path) -> Result<()> {
    let dir = out_dir.join(NAME);
    std::fs::create_dir_all(&dir).map_err(|e| io_err(&dir, e))?;
    let one = |s: &Scene, what: &str| -> Result<std::path::PathBuf> {
        let r = s.render(paths, &dir.join(what))?;
        let first = r.beauty.first().cloned().or(r.emission);
        first.ok_or_else(|| tool_err("hero-proof", format!("{what}: no picture came out")))
    };
    let s = scene()?;
    let (lit, parts) = (switched_on(&s), s.parts.len());
    let screen = Screen::new(Form::Round(1.0));
    let mut master = img::load(&one(&s, "plate")?)?;
    let room = gate::check(&super::ship::film(&master, 1), Level::Normal)
        .room()
        .min(0.0);
    img::gain(&mut master, room);
    let plate = super::ship::film(&master, 1);
    println!("  plate: {STOPS} stops in the render, {room:+.2} in the master");
    let print = one(&s.clone().print_pass(&PRINTED, PRINT), "print")?;
    let print = finish(&img::load(&print)?.to_channels(4), 2, roll_off(Level::Print), 1);
    let small = |path: &Path| -> Result<Img> { Ok(img::box_down(&img::load(path)?.to_channels(4), 2)) };
    let shadow = small(&one(&s.shadow_pass(screen.picture_z()), "shadow")?)?;
    let light = small(&one(&lit.clone().light_pass(), "light")?)?;
    for (im, name, level) in [(&plate, "plate", Level::Normal), (&print, "print", Level::Print)] {
        let report = gate::check(im, level);
        println!("  {name}: {report}");
        for fault in report.faults() {
            println!("  {name}: no: {fault}");
        }
    }
    for line in super::ship::rims(&lit, &plate) {
        println!("  {line}");
    }
    for (im, name) in [
        (&plate, "plate"),
        (&print, "print"),
        (&shadow, "shadow"),
        (&light, "light"),
    ] {
        img::save_png(im, &out_dir.join(format!("{NAME}_{name}.png")), false, true)?;
    }
    let picture = picture(plate.w, plate.h)?;
    let whole = layers(&plate, &print, &picture, &shadow, &light, [0.06, 0.62, 0.16]);
    let to = out_dir.join(format!("{NAME}.png"));
    img::save_png(&whole, &to, false, true)?;
    println!("  {}: {}x{} at 1:1, {parts} parts", to.display(), whole.w, whole.h);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_example_is_one_scene_in_which_every_name_is_used_once() {
        let s = scene().unwrap();
        let mut names: Vec<&str> = s.parts.iter().map(|p| p.name.as_str()).collect();
        let n = names.len();
        names.sort_unstable();
        names.dedup();
        assert_eq!(names.len(), n, "two parts of one name");
        assert!(
            PRINTED.iter().all(|p| s.parts.iter().any(|q| q.name == *p)),
            "print by name"
        );
        // The lit scene is the same scene: only the lamp's glass and the stones' glow differ.
        let lit = switched_on(&s);
        assert_eq!(lit.parts.len(), n);
        let changed = s.parts.iter().zip(&lit.parts).filter(|(a, b)| a != b).count();
        assert_eq!(changed, 1 + 4, "the lamp and the four stones");
    }

    #[test]
    fn the_layers_add_up_in_linear_light() {
        let flat = |v: f32, a: f32| {
            let v = img::srgb_encode(v);
            Img::from_fn(2, 2, 4, move |_, _| [v, v, v, a])
        };
        let (none, half) = (flat(0.0, 0.0), flat(0.6, 0.5));
        let out = |print: &Img| {
            layers(
                &flat(0.1, 1.0),
                print,
                &flat(0.5, 1.0),
                &flat(0.0, 0.25),
                &flat(0.2, 1.0),
                [0.0, 1.0, 0.5],
            )
        };
        // Print that covers half a pixel hides half of the plate there.
        let printed = img::srgb_decode(out(&half).get(0, 0, 0));
        assert!((printed - (0.3 + 0.05 + 0.28125)).abs() < 1e-3, "{printed}");
        let out = out(&none);
        let at = |c: usize| img::srgb_decode(out.get(0, 0, c));
        // 0.1 of the plate, 0.5 * 0.75 * 0.75 of the picture, and the lamp in green and half in blue.
        for (c, want) in [(0, 0.38125), (1, 0.58125), (2, 0.48125)] {
            assert!((at(c) - want).abs() < 1e-3, "{c}: {}", at(c));
        }
    }
}
