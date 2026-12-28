//! TreadSeismograph's bespoke assets (`assets/clusters/tread_seismograph/`), set
//! `tread_seismograph`: the smoked paper's grain (ComfyUI) and the recorder's hardware (Blender).
//!
//! **Step 1, ComfyUI.** A coat of lamp black on paper, flat-lit, two seeds. The dash takes only
//! its fine grain, as a tile it scrolls with the paper while the car is parked or creeping; at
//! speed the grain runs together and only what is constant along the belt is left.
//!
//! **Step 2, Blender.** Four drum recorders in two rows with their pens, the rpm rail with its
//! stylus, and the limiter stop: one lit assembly ([`scene::SCENE`]), modelled after the Weston and
//! Wiechert drums and the Kinemetrics pen box (`D:\FH6\dashes\tread_seismograph\references\`). The
//! dash is a perspective picture, so the plates are rendered through its own pinhole, one per view,
//! and land on the same pixels (Lead · Design, 2026-12-22 07:12: yes to this for FG12). Still parts
//! are lit by one studio in three positions the dash blends by lateral g; parts that move are
//! plates of their own.
//!
//! Every master is 16 bit at [`SCALE`] times its size on screen. Its highlights are rolled off
//! under the static caps ([`KNEE`], [`TOP`]), it is measured at its size on screen ([`CAPS`]; a plate over
//! a cap stops the build), box filtered to [`RUNTIME`] times and packed into one atlas per view.
//! `plates.json` says where each plate lies in the atlas and on the screen.
//!
//! `cargo run --release -p asset-forge -- --masters tread_seismograph build --set
//! tread_seismograph` (hold the local GPU lock; `--only soot` or `--only plates` runs one step).
//! Each step is cached by its fingerprint, so a rebuild with nothing changed uses no GPU.
mod scene;

use crate::ctx::Ctx;
use crate::error::{io_err, tool_err, Result};
use crate::hero::texture::{self, Recipe};
use crate::img::{self, Img};
use serde_json::{json, Value};
use std::fmt::Write as _;
use std::path::{Path, PathBuf};

/// The dash's runtime asset folder (repo-relative).
const DIR: &str = "assets/clusters/tread_seismograph";

/// This dash's folder name inside the scratch and masters stores.
const NAME: &str = "tread_seismograph";

// ---------------------------------------------------------------- the paper's grain (ComfyUI)

/// Size of each soot master (px).
const SOOT_SIZE: usize = 4096;

/// Shared positive prompt: the material only, flat-lit, from straight above.
const SOOT_PROMPT: &str = "macro photograph of a uniform matte coating of lamp black carbon soot \
    on smooth paper, fine powdery velvety micro grain evenly spread over the whole surface, like \
    black velvet or matte charcoal pigment, uniform even tone, very low contrast, near black, flat \
    top-down orthographic view filling the whole frame, even diffuse light, seamless tileable texture";

/// Shared negative prompt: anything the dash must draw itself, and anything that is not soot.
const SOOT_NEGATIVE: &str = "text, numbers, letters, writing, scratches, lines, traces, graph, \
    grid, ruling, stripes, fibres, paper texture fibres, wrinkles, folds, burn holes, embers, fire, \
    flame, sparks, smoke, clouds, fog, mist, swirls, plumes, billows, large shapes, blotches, \
    gradient, glossy, specular highlight, vignette, colour, brown, sepia, blue, perspective, \
    edges, border, frame, watermark";

/// The candidates: one prompt, two seeds, so the 1:1 vet has a choice. (Seeds 630 101 and 630 102
/// of 2026-12-16 asked for "smoke density clouds" and got smoke clouds: rejected.)
const SOOT: [Recipe; 2] = [
    Recipe {
        name: "tread_seismograph_soot_c",
        prompt: SOOT_PROMPT,
        negative: SOOT_NEGATIVE,
        seed: 630_103,
    },
    Recipe {
        name: "tread_seismograph_soot_d",
        prompt: SOOT_PROMPT,
        negative: SOOT_NEGATIVE,
        seed: 630_104,
    },
];

/// Which candidate the grain tile is made from.
const GRAIN_FROM: usize = 0;

/// The grain tile's size (px); the dash lays it at twice the front pens' screen scale, so it
/// repeats every 1.87 m of paper.
const GRAIN_SIZE: usize = 1024;

/// Blur radius of the shading taken out of the soot (px of the tile), and the opacity of one
/// standard deviation of its grain, lighter (soot rubbed thin, the paper's cream) and darker.
const GRAIN_FLAT: usize = 6;
const GRAIN_OPACITY: (f32, f32) = (0.045, 0.16);
const GRAIN_LIGHT: [f32; 3] = [1.0, 0.96, 0.89];

// ---------------------------------------------------------------- the picture's geometry

/// Model px per metre: the size on screen of a part at the front pens in the cockpit view.
const PX_PER_M: f32 = 820.0 / 3.0;

/// Heights in the model (px down the screen): the road, the drums' axles, the pens' rod.
const GROUND: f32 = 206.0;
const AXLE_Y: f32 = 217.0;
const ROD_Y: f32 = 171.0;

/// The two rows, rear first (drawn first): name, half track and distance behind the front row (m).
const ROWS: [(&str, f32, f32); 2] = [("rear", 0.9, 2.6), ("front", 2.0, 0.0)];

/// Poses of the needle bar: on the paper, half way, up.
const LIFTS: usize = 3;

/// Places along the rail the stylus is rendered at; the dash blends the two next to the value, so
/// the head keeps its own perspective all the way along.
const PLACES: usize = 9;

/// Studio positions of the still parts (degrees about the vertical): rest, then the two ends of
/// the swing.
const SWING: [f32; 3] = [0.0, 24.0, -24.0];

/// One camera view of the dash: its envelope, the pinhole and the rpm rail (screen px round the
/// view's anchor).
struct View {
    name: &'static str,
    env: [f32; 4],
    focal: f32,
    horizon: f32,
    /// Height of the eye over the road and its distance to the front pens (m).
    eye: [f32; 2],
    /// The rpm scale: 0 rpm, the limiter, the scale's line and the rail under it.
    scale: [f32; 4],
    /// Height of the stop's block and of the stylus head, before `size`.
    heights: [f32; 2],
    /// Size of the rail's hardware: 1 in the two big views.
    size: f32,
    /// Whether the four recorders are rendered for this view too.
    machine: bool,
}

/// The approved board's views (R2.1), and the binnacle box (`COMPACT-BOX.md`). The hood's front row
/// stands 3.15 m away instead of 2.89, so that the modelled drums and uprights fit over the
/// envelope's lower edge. The box shows the cockpit's machine at 0.88 of its size, from the
/// cockpit's plates; its larger rail is its own.
const VIEWS: [View; 3] = [
    View {
        name: "cockpit",
        env: [-720.0, -320.0, 1440.0, 560.0],
        focal: 820.0,
        horizon: -122.0,
        eye: [1.2, 3.0],
        scale: [-612.0, -96.0, -206.0, -188.0],
        heights: [40.0, 30.0],
        size: 1.0,
        machine: true,
    },
    View {
        name: "hood",
        env: [-880.0, -220.0, 1760.0, 400.0],
        focal: 900.0,
        horizon: -112.0,
        eye: [0.9, 3.15],
        scale: [-760.0, -78.0, -164.0, -150.0],
        heights: [32.0, 26.0],
        size: 1.0,
        machine: true,
    },
    View {
        name: "compact",
        env: [-600.0, -270.0, 1200.0, 540.0],
        focal: 820.0 * 0.88,
        horizon: -62.0,
        eye: [1.2, 3.0],
        scale: [-556.0, -128.0, -183.0, -154.0],
        heights: [34.0, 26.0],
        size: 1.6,
        machine: false,
    },
];

impl View {
    /// Where a point of the model (px; x right, y down, z towards the eye) lands on the screen.
    fn project(&self, [x, y, z]: [f32; 3]) -> [f32; 2] {
        let far = self.eye[1] * PX_PER_M - z;
        [
            self.focal * x / far,
            self.horizon + self.focal * (y - GROUND + self.eye[0] * PX_PER_M) / far,
        ]
    }

    /// The whole-px screen rect `[x, y, w, h]` round a box of the model, 3 px wider all round and
    /// kept inside the envelope.
    fn rect(&self, lo: [f32; 3], hi: [f32; 3]) -> [i32; 4] {
        let (mut min, mut max) = ([f32::MAX; 2], [f32::MIN; 2]);
        for corner in 0..8 {
            let pick = |axis: usize| if corner >> axis & 1 == 0 { lo[axis] } else { hi[axis] };
            let p = self.project([pick(0), pick(1), pick(2)]);
            for axis in 0..2 {
                min[axis] = min[axis].min(p[axis]);
                max[axis] = max[axis].max(p[axis]);
            }
        }
        let side = |axis: usize| {
            let a = (min[axis].floor() - 3.0).max(self.env[axis]);
            let b = (max[axis].ceil() + 3.0).min(self.env[axis] + self.env[axis + 2]);
            (a as i32, (b - a) as i32)
        };
        let ((x, w), (y, h)) = (side(0), side(1));
        [x, y, w, h]
    }
}

/// One plate: a group of parts in one view, cut to its screen rect.
struct Plate {
    name: String,
    view: usize,
    rect: [i32; 4],
    /// Layers of the scene to show, and those that are not there at all (a trailing `*` matches
    /// any ending); the rest still throw their shadows and reflections.
    show: Vec<String>,
    hide: Vec<String>,
    /// One master per studio position.
    keys: &'static [f32],
    light: Light,
}

/// How a plate is lit.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Light {
    Studio,
    /// In the studio, with the running wheels averaged over one spoke pitch.
    Running,
    /// Only by the lamp inside it: the dash adds this over the unlit part.
    Lamp,
}

/// Every layer whose name starts with `stem`.
fn all(stem: &str) -> String {
    format!("{stem}*")
}

/// The plates of view `v`, back to front.
fn plates(v: usize) -> Vec<Plate> {
    let mut out = if VIEWS[v].machine {
        machine_plates(v)
    } else {
        Vec::new()
    };
    out.extend(rail_plates(v));
    out
}

/// A plate with one master.
fn plate(view: usize, name: String, rect: [i32; 4], show: Vec<String>, hide: Vec<String>, light: Light) -> Plate {
    Plate {
        name,
        view,
        rect,
        show,
        hide,
        keys: &SWING[..1],
        light,
    }
}

/// The belts, the two rows, their running wheels and the four pens in every pose.
fn machine_plates(v: usize) -> Vec<Plate> {
    let view = &VIEWS[v];
    let movers = || vec![all("front_pen"), all("rear_pen"), all("rpm_"), all("stylus_")];
    let with = |mut hide: Vec<String>, more: &[&str]| {
        hide.extend(more.iter().map(ToString::to_string));
        hide
    };
    let mut out = Vec::new();

    let edge = ROWS[1].1 * PX_PER_M + 61.0;
    out.push(plate(
        v,
        "belts".into(),
        view.rect([-edge, GROUND, -34_000.0], [edge, GROUND, 5.0]),
        vec!["belts".into(), "lip".into()],
        movers(),
        Light::Studio,
    ));
    for (row, lane, back) in ROWS {
        let (lane, z) = (lane * PX_PER_M, -back * PX_PER_M);
        let end = lane + 95.0;
        out.push(Plate {
            keys: &SWING,
            ..plate(
                v,
                format!("row_{row}"),
                view.rect([-end, ROD_Y - 10.0, z - 13.0], [end, AXLE_Y + 13.0, z + 16.0]),
                vec![
                    row.into(),
                    format!("{row}_wrap"),
                    format!("{row}_flangeL"),
                    format!("{row}_flangeR"),
                ],
                with(movers(), &["lip"]),
                Light::Studio,
            )
        });
        for (side, sign) in [("L", -1.0), ("R", 1.0)] {
            let x = sign * lane;
            let (a, b) = (x - sign * 60.0, x - sign * 72.0);
            out.push(plate(
                v,
                format!("spun_{row}{side}"),
                view.rect([a.min(b), AXLE_Y - 13.4, z - 13.4], [a.max(b), AXLE_Y + 13.4, z + 13.4]),
                vec![format!("{row}_flange{side}")],
                with(movers(), &["lip"]),
                Light::Running,
            ));
            for lift in 0..LIFTS {
                let pen = format!("{row}_pen{side}");
                let bar = |i: usize| format!("{pen}_bar{i}");
                let others = ["front_penL", "front_penR", "rear_penL", "rear_penR"];
                let mut hide: Vec<String> = others.iter().filter(|p| **p != pen).map(|p| all(p)).collect();
                hide.extend((0..LIFTS).filter(|i| *i != lift).map(bar));
                hide.extend([all("rpm_"), all("stylus_"), "lip".into()]);
                out.push(plate(
                    v,
                    format!("pen_{row}{side}_{lift}"),
                    view.rect([x - 21.5, ROD_Y - 26.0, z - 14.0], [x + 21.5, GROUND + 1.0, z + 16.0]),
                    vec![pen.clone(), bar(lift)],
                    hide,
                    Light::Studio,
                ));
            }
        }
    }
    out
}

/// The rpm rail with its stop, and the stylus at every place, each with its lamp as a plate of its
/// own.
fn rail_plates(v: usize) -> Vec<Plate> {
    let view = &VIEWS[v];
    let ([x0, x1, line, rail], [stop, head], size) = (view.scale, view.heights, view.size);
    let px = |n: f32| (n * size).ceil() as i32;
    let (unit, pens) = (format!("rpm_{}", view.name), [all("front_pen"), all("rear_pen")]);
    let away = |more: &[String]| more.iter().chain(&pens).cloned().collect::<Vec<_>>();
    let low = (rail + 14.0 * size).ceil() as i32;
    let top = (line - stop * size / 2.0).floor() as i32 - 4;
    let left = (x0 - 22.0 * size).floor() as i32;
    let mut out = vec![
        plate(
            v,
            "rpm".into(),
            [left, top, (x1 - x0).ceil() as i32 + px(48.0), low - top],
            vec![unit.clone(), format!("{unit}_lens")],
            away(&[all("stylus_"), format!("{unit}_lamp")]),
            Light::Studio,
        ),
        plate(
            v,
            "stop_lit".into(),
            [(x1 + 2.0 * size).floor() as i32, top, px(24.0), px(stop) + 8],
            vec![unit.clone(), format!("{unit}_lens"), format!("{unit}_lamp")],
            away(&[all("stylus_")]),
            Light::Lamp,
        ),
    ];
    let top = (line - head * size / 2.0).floor() as i32 - 5;
    for i in 0..PLACES {
        let x = x0 + (x1 - x0) * i as f32 / (PLACES - 1) as f32;
        let one = format!("stylus_{}_{i}", view.name);
        let rect = [x.round_ties_even() as i32 - px(24.0), top, 2 * px(24.0), low - top];
        let shown = vec![one.clone(), format!("{one}_glass")];
        let hide = away(&[all("stylus_"), all("rpm_")]);
        out.push(plate(
            v,
            format!("stylus_{i}"),
            rect,
            shown.clone(),
            hide.clone(),
            Light::Studio,
        ));
        if i == PLACES / 2 {
            let lit = [shown, vec![format!("{one}_lamp")]].concat();
            out.push(plate(v, "head_lit".into(), rect, lit, hide, Light::Lamp));
        }
    }
    out
}

// ---------------------------------------------------------------- light and materials

/// A soft box: where it stands and what it points at (model px), its size, its power (1 over a
/// white plane = 0.8) and its colour.
struct Card {
    name: &'static str,
    at: [f32; 3],
    aim: [f32; 3],
    size: [f32; 2],
    power: f32,
    color: [f32; 3],
}

const fn card(name: &'static str, at: [f32; 3], size: [f32; 2], power: f32, color: [f32; 3]) -> Card {
    Card {
        name,
        at,
        aim: [0.0, 190.0, 0.0],
        size,
        power,
        color,
    }
}

/// The studio. The powers were balanced from one render's light passes, so that every part keeps
/// its glints and still holds the caps at its size on screen.
const CARDS: [Card; 9] = [
    // Hard key, upper left and in front: chamfers, flange rims, the shadows.
    card(
        "key",
        [-1500.0, -1500.0, 1500.0],
        [420.0, 420.0],
        1.5,
        [1.0, 0.97, 0.92],
    ),
    // A long strip over the row: the line of light on every rod, drum and rim.
    card(
        "strip",
        [-250.0, -1150.0, 520.0],
        [2300.0, 90.0],
        1.06,
        [1.0, 0.99, 0.97],
    ),
    // Overhead sky: the body of every top and shoulder.
    card("sky", [0.0, -1500.0, 100.0], [3600.0, 1100.0], 0.54, [0.97, 0.98, 1.0]),
    // Behind the far end, over the horizon: top faces and the paper's sheen.
    Card {
        aim: [0.0, 206.0, -300.0],
        ..card("back", [0.0, -760.0, -2700.0], [3000.0, 330.0], 1.0, [0.90, 0.95, 1.0])
    },
    // Broad soft cards in front, left and right, 30 degrees up, for the flat faces.
    card(
        "front",
        [-300.0, -900.0, 2000.0],
        [2600.0, 1100.0],
        0.63,
        [1.0, 1.0, 1.0],
    ),
    card(
        "left",
        [-2300.0, -900.0, 500.0],
        [1500.0, 1100.0],
        0.2,
        [0.95, 0.97, 1.0],
    ),
    card(
        "right",
        [2300.0, -900.0, 500.0],
        [1500.0, 1100.0],
        0.23,
        [0.95, 0.97, 1.0],
    ),
    // Cool strip low on the right: the far side of every edge.
    card("rim", [1700.0, 120.0, 700.0], [90.0, 1300.0], 1.54, [0.82, 0.91, 1.0]),
    // Low front strip: the underside of the drums, as a light table would.
    card("under", [200.0, 1000.0, 900.0], [2400.0, 90.0], 0.91, [0.85, 0.92, 1.0]),
];

/// The materials (linear colours; the bare metals are measured ones).
fn materials() -> Vec<Value> {
    let steel = crate::hero::mat::metal::STEEL;
    let turned = |name: &str, color: [f32; 3], rough: f32, aniso: f32, grain: f32, bump: f32| json!({"kind": "turned", "name": name, "color": color, "rough": rough, "aniso": aniso, "grain": grain, "bump": bump});
    let metal = |name: &str, color: [f32; 3], rough: f32, finish: &str, aniso: f32, grain: f32| json!({"kind": "metal", "name": name, "color": color, "rough": rough, "finish": finish, "aniso": aniso, "grain": grain});
    let mut all = vec![
        turned("turned_steel", [0.60, 0.585, 0.56], 0.24, 0.78, 0.45, 0.22),
        turned("straw_axle", [0.74, 0.60, 0.40], 0.20, 0.78, 0.35, 0.22),
        turned("ground_rod", steel, 0.13, 0.45, 0.30, 0.10),
        turned("pen_alu", [0.86, 0.87, 0.89], 0.30, 0.4, 0.35, 0.08),
        metal("knee", [0.80, 0.79, 0.77], 0.12, "polished", 0.0, 0.0),
        metal("needle", [0.86, 0.87, 0.89], 0.60, "bead", 0.0, 0.5),
        metal("edge", [0.70, 0.70, 0.70], 0.16, "polished", 0.0, 0.0),
        metal("edge_dark", [0.30, 0.30, 0.325], 0.17, "polished", 0.0, 0.0),
        metal("bright", [0.72, 0.72, 0.72], 0.20, "polished", 0.0, 0.0),
        metal("black_iron", [0.085, 0.086, 0.094], 0.40, "bead", 0.0, 0.8),
        metal("black_box", [0.10, 0.101, 0.112], 0.36, "bead", 0.0, 0.8),
        metal("cast", [0.46, 0.465, 0.48], 0.36, "bead", 0.0, 0.5),
        metal("pocket", [0.10, 0.10, 0.11], 0.45, "bead", 0.0, 0.9),
        metal("brushed_cover", [0.40, 0.405, 0.42], 0.32, "linear", 0.8, 0.5),
        metal("spun_ring", [0.50, 0.505, 0.52], 0.24, "spun", 0.85, 0.4),
        metal("ledge", [0.16, 0.165, 0.18], 0.34, "bead", 0.0, 0.5),
        json!({"kind": "glass", "name": "lens", "color": [1.0, 1.0, 1.0], "rough": 0.0, "ior": 1.52}),
        json!({"kind": "emission", "name": "lamp_white", "color": [1.0, 0.95, 0.92], "emit_strength": 9.0}),
        json!({"kind": "dielectric", "name": "void", "color": [0.0015, 0.0015, 0.0017], "rough": 0.8, "spec": 0.1}),
        json!({"kind": "dielectric", "name": "paper_core", "color": [0.40, 0.355, 0.285], "rough": 0.7, "spec": 0.2}),
    ];
    all.extend((0..4).map(|i| {
        json!({"kind": "smoked", "name": format!("smoked{i}"), "seed": 11 * i + 1, "rough": 0.55, "spec": 0.5, "coat": 0.35, "coat_rough": 0.40})
    }));
    all
}

/// Master px per screen px, runtime px per screen px, samples and seed.
const SCALE: usize = 4;
const RUNTIME: usize = 2;
const SAMPLES: u32 = 256;
const SEED: u32 = 0;

/// Exposure (stops): real metal colours in a studio, exposed for a dark cockpit.
const EXPOSURE: f32 = -3.0;

/// Blender truncates each normalized f32 border times the output size. For example, the
/// cockpit front pen ends at 412 master px, but (412 / 2240) * 2240 gives 411.99997.
/// Move only an undershooting edge up by one representable step. The camera stays put.
fn render_border(p: &Plate) -> [f32; 4] {
    let [ex, ey, width, height] = VIEWS[p.view].env;
    let [x, y, w, h] = p.rect.map(|n| n as f32);
    let edge = |offset: f32, span: f32| {
        let t = offset / span;
        if t * span < offset {
            t.next_up()
        } else {
            t
        }
    };
    let left = x - ex;
    let top = height - (y - ey);
    [
        edge(left, width),
        edge(left + w, width),
        edge(top - h, height),
        edge(top, height),
    ]
}

/// Everything [`scene::SCENE`] reads.
fn params(out: &Path, plates: &[Plate]) -> Value {
    let views: serde_json::Map<String, Value> = VIEWS
        .iter()
        .map(|v| {
            let [x, y, w, h] = v.env;
            let view = json!({"x": x, "y": y, "w": w, "h": h, "f": v.focal, "yh": v.horizon,
                "eye_px": v.eye[0] * PX_PER_M, "dist_px": v.eye[1] * PX_PER_M});
            (v.name.to_owned(), view)
        })
        .collect();
    let rpm: serde_json::Map<String, Value> = VIEWS
        .iter()
        .map(|v| {
            let ([x0, x1, line, rail], [stop, head]) = (v.scale, v.heights);
            let unit = json!({"x0": x0, "x1": x1, "line": line, "rail": rail, "u": v.size, "stop_h": stop, "head_h": head, "steps": PLACES});
            (v.name.to_owned(), unit)
        })
        .collect();
    let lights: Vec<Value> = CARDS
        .iter()
        .map(|c| json!({"name": c.name, "at": c.at, "aim": c.aim, "size": c.size, "power": c.power, "color": c.color}))
        .collect();
    let jobs: Vec<Value> = plates
        .iter()
        .map(|p| {
            json!({"view": VIEWS[p.view].name, "name": file_stem(p), "scale": SCALE, "rect": p.rect,
                "border": render_border(p),
                "layers": p.show, "hide": p.hide, "swing": p.keys,
                "lamps": p.light == Light::Lamp, "spin": p.light == Light::Running})
        })
        .collect();
    json!({
        "out": out.to_string_lossy(), "seed": SEED, "samples": SAMPLES, "exposure": EXPOSURE,
        "hdri": 0.07, "hdri_rot": -135.0,
        "wheelbase_px": ROWS[0].2 * PX_PER_M, "lane_front_px": ROWS[1].1 * PX_PER_M, "lane_rear_px": ROWS[0].1 * PX_PER_M,
        "views": views, "rpm": rpm, "materials": materials(), "lights": lights, "jobs": jobs,
    })
}

/// A plate's file name without its key: its own name, then its view's.
fn file_stem(p: &Plate) -> String {
    format!("{}_{}", p.name, VIEWS[p.view].name)
}

/// The master of key `k` of a plate.
fn master_file(p: &Plate, k: usize) -> String {
    format!("{}_{k}.png", file_stem(p))
}

// ---------------------------------------------------------------- build

/// Builds the grain tile, then the hardware's plates, then the dash's own ledger.
pub fn build(ctx: &mut Ctx) -> Result<()> {
    let wants = |step: &str| ctx.only.as_deref().is_none_or(|o| step.contains(o) || o.contains(step));
    let (soot, hardware) = (wants("soot"), wants("plates"));
    if soot {
        build_grain(ctx)?;
    }
    if hardware {
        build_plates(ctx)?;
    }
    write_ledger(ctx)
}

/// The masters folder of one step, when a masters store is there.
fn masters(step: &str) -> Result<Option<PathBuf>> {
    let Ok(dir) = crate::lane::masters_dir(NAME) else {
        return Ok(None);
    };
    let dir = dir.join(step);
    std::fs::create_dir_all(&dir).map_err(|e| io_err(&dir, e))?;
    Ok(Some(dir))
}

/// Paints the soot candidates and cuts the grain tile from the chosen one.
fn build_grain(ctx: &Ctx) -> Result<()> {
    let dir = ctx.scratch(NAME)?.join("textures");
    std::fs::create_dir_all(&dir).map_err(|e| io_err(&dir, e))?;
    let store = masters("comfyui")?;
    for (i, r) in SOOT.iter().enumerate() {
        println!("  texture {} (seed {})", r.name, r.seed);
        let path = texture::make_texture(&ctx.paths, r, SOOT_SIZE, &dir)?;
        let im = img::load(&path)?.to_channels(3);
        println!(
            "    {}x{}, tile seam score {:.4}",
            im.w,
            im.h,
            img::tile_seam_score(&im)
        );
        if let Some(d) = &store {
            let dst = d.join(format!("{}.png", r.name));
            std::fs::copy(&path, &dst).map_err(|e| io_err(&dst, e))?;
        }
        if i == GRAIN_FROM {
            let bytes = img::save_png(&grain_tile(&im), &ctx.abs(&format!("{DIR}/grain.png")), false, true)?;
            println!("    {DIR}/grain.png, {} KB", bytes / 1024);
        }
    }
    Ok(())
}

/// The soot's fine grain alone, as light and dark specks of straight alpha: the paper's own colour
/// and its bands are in the plates.
fn grain_tile(soot: &Img) -> Img {
    let small = img::box_down(soot, (soot.w / GRAIN_SIZE).max(1));
    let (w, h) = (small.w, small.h);
    let light: Vec<f32> = small
        .data
        .chunks_exact(4)
        .map(|p| img::luma(p[0], p[1], p[2]))
        .collect();
    let mut shade = light.clone();
    for _ in 0..3 {
        shade = img::box_blur_wrap(&shade, w, h, GRAIN_FLAT);
    }
    let grain: Vec<f32> = light.iter().zip(&shade).map(|(a, b)| a - b).collect();
    let spread = (grain.iter().map(|g| g * g).sum::<f32>() / grain.len().max(1) as f32)
        .sqrt()
        .max(1e-9);
    Img::from_fn(w, h, 4, |x, y| {
        let g = (grain[y * w + x] / spread).clamp(-3.0, 3.0);
        if g > 0.0 {
            [GRAIN_LIGHT[0], GRAIN_LIGHT[1], GRAIN_LIGHT[2], g * GRAIN_OPACITY.0]
        } else {
            [0.0, 0.0, 0.0, -g * GRAIN_OPACITY.1]
        }
    })
}

/// The caps on still parts in relative luminance (AGENTS.md 3A to 3D, Asset check A10, read on
/// every key and sprite): 95 % of a part under the first, nothing over the second.
const CAPS: (f32, f32) = (0.20, 0.35);

/// Where highlights start to bend, and the luminance they bend towards and never reach. The rpm
/// rail is a thin rod that carries one line of light from end to end, so that line, and not a
/// twentieth of the part, is its brightest: it bends towards the lower of the two.
const KNEE: f32 = 0.04;
const TOP: f32 = 0.30;
const RAIL_TOP: f32 = 0.195;

/// The ceiling of a plate's highlights.
fn top(p: &Plate) -> f32 {
    if p.name == "rpm" {
        RAIL_TOP
    } else {
        TOP
    }
}

/// Rolls the highlights of a straight-alpha, sRGB-encoded image off under `top`; colour keeps its
/// hue.
fn roll_off(im: &mut Img, top: f32) {
    let knee = KNEE;
    for p in im.data.chunks_exact_mut(4) {
        let y = img::luma(p[0], p[1], p[2]);
        if y > knee {
            let rolled = knee + (top - knee) * (1.0 - (-(y - knee) / (top - knee)).exp());
            for v in &mut p[..3] {
                *v = img::srgb_encode(img::srgb_decode(*v) * rolled / y);
            }
        }
    }
}

/// Luminance from which a part counts as lit (the film checklist's own threshold, FG3).
const LIT: f32 = 0.002;

/// Luminance of a part at its size on screen.
#[derive(Debug, Clone, Copy)]
struct Lit {
    p5: f32,
    p50: f32,
    p95: f32,
    max: f32,
    /// Share of the part that is lit: over [`LIT`].
    share: f32,
}

/// Measures a master box filtered to 1:1, where the part covers over half a pixel.
fn measure(master: &Img) -> Option<Lit> {
    let small = img::box_down(master, SCALE);
    let mut y: Vec<f32> = small
        .data
        .chunks_exact(4)
        .filter(|p| p[3] > 0.5)
        .map(|p| img::luma(p[0], p[1], p[2]))
        .collect();
    y.sort_by(f32::total_cmp);
    let at = |q: f32| y.get(((y.len().max(1) - 1) as f32 * q).round() as usize).copied();
    Some(Lit {
        p5: at(0.05)?,
        p50: at(0.50)?,
        p95: at(0.95)?,
        max: at(1.0)?,
        share: y.iter().filter(|v| **v > LIT).count() as f32 / y.len() as f32,
    })
}

/// Additive lamps bypass the caps. Every other key must be measurable at screen size.
fn grade_master(master: &mut Img, part: &Plate, key: usize) -> Result<Option<Lit>> {
    if part.light == Light::Lamp {
        return Ok(None);
    }
    roll_off(master, top(part));
    let lit = measure(master).ok_or_else(|| {
        let file = master_file(part, key);
        tool_err(
            NAME,
            format!("{file} has no pixel over half coverage at 1:1 for the static caps"),
        )
    })?;
    Ok(Some(lit))
}

/// To 8 bit with a dither, so the paper's near-black gradients do not break into steps. Black stays
/// black.
fn dithered(im: &Img) -> Img {
    let mut out = im.clone();
    for (i, p) in out.data.chunks_exact_mut(4).enumerate() {
        let mut h = i as u32 ^ 0x9E37_79B9;
        for _ in 0..2 {
            h = (h ^ (h >> 16)).wrapping_mul(0x45d9_f3b5);
        }
        let threshold = (h >> 8) as f32 / 16_777_216.0;
        for v in &mut p[..3] {
            *v = (*v * 255.0 + threshold).floor().clamp(0.0, 255.0) / 255.0;
        }
    }
    out
}

/// Clear px between two plates of an atlas: enough for the two mip levels the dash can reach.
const PAD: usize = 8;

/// Lays boxes on shelves, tallest first, in an atlas `width` px wide. Returns each box's corner, in
/// the order given, and the atlas's height.
fn shelves(boxes: &[[usize; 2]], width: usize) -> (Vec<[usize; 2]>, usize) {
    let mut order: Vec<usize> = (0..boxes.len()).collect();
    order.sort_by_key(|i| (std::cmp::Reverse(boxes[*i][1]), *i));
    let mut at = vec![[0, 0]; boxes.len()];
    let (mut x, mut y, mut tall) = (PAD, PAD, 0);
    for i in order {
        let [w, h] = boxes[i];
        if x > PAD && x + w + PAD > width {
            (x, y, tall) = (PAD, y + tall + PAD, 0);
        }
        at[i] = [x, y];
        x += w + PAD;
        tall = tall.max(h);
    }
    (at, y + tall + PAD)
}

/// The scene's script: the hero library's helpers and materials, then this dash's scene.
fn script() -> Result<String> {
    let hero = crate::hero::bpy::HERO;
    let (library, _) = hero.split_once("\nsc = reset()").ok_or_else(|| {
        tool_err(
            NAME,
            "the hero bpy changed: its scene no longer starts with `sc = reset()`",
        )
    })?;
    Ok(format!("{library}\n{}", scene::SCENE))
}

/// Renders the masters into `out`. Those the same scene has rendered already stay, so a run that the
/// card's time limit cut short goes on where it stopped; retried once, as another job may have held
/// the card.
fn render(ctx: &Ctx, out: &Path, plates: &[Plate]) -> Result<()> {
    std::fs::create_dir_all(out).map_err(|e| io_err(out, e))?;
    let (source, params) = (script()?, params(out, plates));
    let text = params.to_string();
    let fp = crate::ledger::fingerprint(&[source.as_bytes(), crate::recipes::PRELUDE.as_bytes(), text.as_bytes()]);
    let fp_path = out.join(".fp");
    let files: Vec<PathBuf> = plates
        .iter()
        .flat_map(|p| (0..p.keys.len()).map(|k| out.join(master_file(p, k))))
        .collect();
    let left = || files.iter().filter(|f| !f.is_file()).count();
    if !std::fs::read_to_string(&fp_path).is_ok_and(|s| s.trim() == fp) {
        for f in files.iter().filter(|f| f.is_file()) {
            std::fs::remove_file(f).map_err(|e| io_err(f, e))?;
        }
        std::fs::write(&fp_path, &fp).map_err(|e| io_err(&fp_path, e))?;
    }
    if left() == 0 {
        println!("  plates: cached");
        return Ok(());
    }
    println!("  blender: {} of {} masters, {SAMPLES} samples", left(), files.len());
    if let Err(first) = crate::blender::run(&ctx.paths, NAME, &source, &params) {
        eprintln!("  {} left; going on after: {first}", left());
        std::thread::sleep(std::time::Duration::from_secs(20));
        crate::blender::run(&ctx.paths, NAME, &source, &params)?;
    }
    Ok(())
}

/// Renders the hardware, keeps the graded masters, and packs each view's atlas and the table.
fn build_plates(ctx: &Ctx) -> Result<()> {
    let out = ctx.scratch(NAME)?.join("plates");
    let store = masters("blender")?;
    let all: Vec<Plate> = (0..VIEWS.len()).flat_map(plates).collect();
    render(ctx, &out, &all)?;

    let mut table = serde_json::Map::new();
    let mut over = Vec::new();
    println!("  luminance at 1:1          p5    p50    p95    max  lit");
    for (v, view) in VIEWS.iter().enumerate() {
        let (mut names, mut rects, mut runtime) = (Vec::new(), Vec::new(), Vec::new());
        for p in all.iter().filter(|p| p.view == v) {
            for k in 0..p.keys.len() {
                let mut master = img::load(&out.join(master_file(p, k)))?.to_channels(4);
                let want = [p.rect[2] as usize * SCALE, p.rect[3] as usize * SCALE];
                if [master.w, master.h] != want {
                    let got = [master.w, master.h];
                    return Err(tool_err(
                        NAME,
                        format!("{} is {got:?}, not {want:?}", master_file(p, k)),
                    ));
                }
                if let Some(l) = grade_master(&mut master, p, k)? {
                    let file = master_file(p, k);
                    println!(
                        "    {file:<24} {:.4} {:.4} {:.3} {:.3} {:3.0}%",
                        l.p5,
                        l.p50,
                        l.p95,
                        l.max,
                        l.share * 100.0
                    );
                    if l.p95 > CAPS.0 || l.max > CAPS.1 {
                        over.push(file);
                    }
                }
                if let Some(d) = &store {
                    img::write_file(&d.join(master_file(p, k)), &img::encode_png(&master, true, true)?)?;
                }
                names.push(if p.keys.len() > 1 {
                    format!("{}_k{k}", p.name)
                } else {
                    p.name.clone()
                });
                rects.push(p.rect);
                runtime.push(img::box_down(&master, SCALE / RUNTIME));
            }
        }
        let sizes: Vec<[usize; 2]> = runtime.iter().map(|m| [m.w, m.h]).collect();
        let width = sizes.iter().map(|s| s[0]).max().unwrap_or(0) + 2 * PAD;
        let (at, height) = shelves(&sizes, width);
        let mut atlas = Img::new(width, height, 4);
        for (m, [x, y]) in runtime.iter().zip(&at) {
            atlas.paste(m, *x, *y);
        }
        let rows: Vec<Value> = (0..names.len())
            .map(|i| json!({"name": names[i], "px": [at[i][0], at[i][1], sizes[i][0], sizes[i][1]], "rect": rects[i]}))
            .collect();
        table.insert(view.name.into(), json!({"size": [width, height], "plates": rows}));
        if over.is_empty() {
            let rel = format!("{DIR}/{}.png", view.name);
            let bytes = img::save_png(&dithered(&atlas), &ctx.abs(&rel), false, true)?;
            println!("    {rel}, {width}x{height}, {} KB", bytes / 1024);
        }
    }
    if !over.is_empty() {
        let list = over.join(", ");
        return Err(tool_err(NAME, format!("over the static caps {CAPS:?}: {list}")));
    }
    let text = serde_json::to_string_pretty(&table).map_err(|e| tool_err(NAME, e.to_string()))?;
    img::write_file(&ctx.abs(&format!("{DIR}/plates.json")), text.as_bytes())?;
    Ok(())
}

/// Writes the dash's own ledger from the files that are there.
fn write_ledger(ctx: &Ctx) -> Result<()> {
    let mut md = String::from(
        "# TreadSeismograph assets\n\nBuilt by `cargo run --release -p asset-forge -- --masters tread_seismograph build --set tread_seismograph` (recipe `tools/asset-forge/src/recipes/tread_seismograph.rs`). The dash draws a plain procedural part for each when a file is missing.\n\n| File | Kind | Size | Bytes | Generator (recipe + seed) | Licence | Used for |\n|---|---|---|---|---|---|---|\n",
    );
    let blender = format!(
        "blender:recipes/tread_seismograph/scene.rs (Cycles {SAMPLES} samples, seed {SEED}, {SCALE}x masters in 16 bit, highlights rolled off from {KNEE} to {TOP} ({RAIL_TOP} on the rail), box filtered to {RUNTIME}x, dithered); masters `masters\\blender\\`"
    );
    let soot = &SOOT[GRAIN_FROM];
    let comfy = format!(
        "comfyui:hero::texture::make_texture (SDXL base 1.0 + refiner, seam pass, 4x-UltraSharp) seed={} prompt=\"{}\" → grain only (high pass), {GRAIN_SIZE} px; master `masters\\comfyui\\{}.png`",
        soot.seed, soot.prompt, soot.name
    );
    let files = [
        (
            "cockpit.png",
            "colour, straight alpha, atlas",
            &blender,
            "MIT (asset-forge)",
            "belts, rows, wheels, pens, rpm rail, stylus and stop of the cockpit view",
        ),
        (
            "hood.png",
            "colour, straight alpha, atlas",
            &blender,
            "MIT (asset-forge)",
            "the same parts of the hood view",
        ),
        (
            "compact.png",
            "colour, straight alpha, atlas",
            &blender,
            "MIT (asset-forge)",
            "the larger rpm rail, stylus and stop of the binnacle box (its recorders come from `cockpit.png`)",
        ),
        (
            "grain.png",
            "light and dark specks, straight alpha, tile",
            &comfy,
            "CreativeML Open RAIL++-M output (SDXL); MIT (asset-forge)",
            "the paper's grain while the car is parked or creeping",
        ),
    ];
    for (file, kind, generator, licence, used) in files {
        let path = ctx.abs(&format!("{DIR}/{file}"));
        let Ok(bytes) = std::fs::read(&path) else { continue };
        let (w, h) = crate::lane::png_size(&bytes).unwrap_or_default();
        let _ = writeln!(
            md,
            "| `{file}` | {kind} | {w}x{h} | {} KB | {generator} | {licence} | {used} |",
            bytes.len() / 1024
        );
    }
    md.push_str("| `plates.json` | table | | | the same recipe | MIT (asset-forge) | where each plate lies in its atlas (`px`) and on the screen (`rect`, round the view's anchor); the dash's tests hold its own table against it |\n");
    img::write_file(&ctx.abs(&format!("{DIR}/ASSETS.md")), md.as_bytes())?;
    println!("  wrote {DIR}/ASSETS.md");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn near(a: f32, b: f32) -> bool {
        (a - b).abs() < 0.06
    }

    #[test]
    fn candidates_have_distinct_names_and_seeds() {
        assert_ne!(SOOT[0].name, SOOT[1].name);
        assert_ne!(SOOT[0].seed, SOOT[1].seed);
        assert!(SOOT.iter().all(|r| r.name.starts_with(NAME)));
    }

    #[test]
    fn the_prompt_asks_for_soot_and_rejects_what_the_dash_draws() {
        for word in ["soot", "paper", "uniform", "flat top-down", "seamless tileable"] {
            assert!(SOOT_PROMPT.contains(word), "{word}");
        }
        for word in [
            "text",
            "scratches",
            "lines",
            "traces",
            "grid",
            "glossy",
            "colour",
            "smoke",
            "clouds",
        ] {
            assert!(SOOT_NEGATIVE.contains(word), "{word}");
        }
    }

    #[test]
    fn the_pinhole_is_the_boards() {
        // Front and rear pens on the paper (board R2.1; hood after its row moved to 3.15 m).
        let pens = |v: &View, row: (&str, f32, f32)| v.project([row.1 * PX_PER_M, GROUND, -row.2 * PX_PER_M]);
        let [cockpit, hood, compact] = &VIEWS;
        let at = [
            pens(cockpit, ROWS[1]),
            pens(cockpit, ROWS[0]),
            pens(hood, ROWS[1]),
            pens(hood, ROWS[0]),
        ];
        let board = [[546.67, 206.0], [131.79, 53.71], [571.43, 145.14], [140.87, 28.87]];
        for (a, b) in at.iter().zip(&board) {
            assert!(near(a[0], b[0]) && near(a[1], b[1]), "{a:?} is not {b:?}");
        }
        // The binnacle box shows the cockpit's machine, only smaller and moved.
        for row in ROWS {
            let ([x, y], [cx, cy]) = (pens(cockpit, row), pens(compact, row));
            assert!(near(cx, 0.88 * x) && near(cy - compact.horizon, 0.88 * (y - cockpit.horizon)));
        }
    }

    #[test]
    fn every_plate_is_whole_and_inside_its_view() {
        for (v, view) in VIEWS.iter().enumerate() {
            let plates = plates(v);
            let machine = if view.machine { 1 + 2 * (1 + 2 * (1 + LIFTS)) } else { 0 };
            assert_eq!(plates.len(), machine + 2 + PLACES + 1);
            let mut names: Vec<&str> = plates.iter().map(|p| p.name.as_str()).collect();
            names.sort_unstable();
            names.dedup();
            assert_eq!(names.len(), plates.len(), "every name once");
            let [ex, ey, ew, eh] = view.env.map(|n| n as i32);
            for p in &plates {
                let [x, y, w, h] = p.rect;
                assert!(w > 0 && h > 0, "{}", p.name);
                assert!(
                    x >= ex && y >= ey && x + w <= ex + ew && y + h <= ey + eh,
                    "{} {:?}",
                    p.name,
                    p.rect
                );
            }
            // Nothing of the machine is cut off at the envelope's lower edge.
            let low = view.project([0.0, AXLE_Y + 13.0, 16.0])[1];
            assert!(low + 2.0 < (ey + eh) as f32, "{low}");
        }
    }

    #[test]
    fn the_serialized_render_borders_land_on_the_exact_master_pixels() {
        let all: Vec<_> = (0..VIEWS.len()).flat_map(plates).collect();
        let scene = params(Path::new("."), &all);
        let jobs = scene["jobs"].as_array().unwrap();
        assert_eq!(jobs.len(), all.len());
        for (p, job) in all.iter().zip(jobs) {
            let [x, y, w, h] = p.rect;
            let [ex, ey, ew, eh] = VIEWS[p.view].env.map(|n| n as i32);
            let k = SCALE as i32;
            let pixels = |i: usize, span: i32| {
                let edge = job["border"][i].as_f64().unwrap() as f32;
                assert!((0.0..=1.0).contains(&edge));
                (edge * (span * k) as f32) as i32
            };
            let [left, right, bottom, top] = [pixels(0, ew), pixels(1, ew), pixels(2, eh), pixels(3, eh)];
            assert_eq!(
                [left, eh * k - top, right - left, top - bottom],
                [(x - ex) * k, (y - ey) * k, w * k, h * k],
                "{}",
                file_stem(p)
            );
        }
    }

    #[test]
    fn the_scene_knows_every_layer_and_material_the_recipe_names() {
        let scene = scene::SCENE;
        for m in materials() {
            let name = m["name"].as_str().unwrap().trim_end_matches(char::is_numeric);
            assert!(scene.contains(name), "{name}");
        }
        for layer in [
            "_wrap", "_flange", "_pen", "_bar%d", "_lens", "_lamp", "_glass", "'belts'", "'lip'", "'rpm_'", "'stylus_",
        ] {
            assert!(scene.contains(layer), "{layer}");
        }
        assert!(scene.trim_end().ends_with("done()"));
        assert!(scene.contains("LIFTS = (0.0, 4.4, 8.8)"), "three poses, as LIFTS says");
        assert!(
            script().unwrap().contains("def principled"),
            "the hero library comes first"
        );
    }

    #[test]
    fn highlights_roll_off_under_the_cap_and_the_rest_is_untouched() {
        for (top, cap) in [(TOP, CAPS.1), (RAIL_TOP, CAPS.0)] {
            assert!(top < cap);
            let mut last = -1.0;
            for i in 0..=100 {
                let v = i as f32 / 100.0;
                let mut im = Img::from_fn(1, 1, 4, |_, _| [v, v, v, 0.5]);
                roll_off(&mut im, top);
                let (before, after) = (img::srgb_decode(v), img::srgb_decode(im.data[0]));
                assert!(after > last && after <= top + 1e-4, "{after}");
                assert!(before > KNEE || im.data[0] == v);
                assert_eq!(im.data[3], 0.5);
                last = after;
            }
        }
    }

    #[test]
    fn required_hardware_needs_a_sample_after_box_filtering() {
        for p in (0..VIEWS.len()).flat_map(plates) {
            for key in 0..p.keys.len() {
                let file = master_file(&p, key);
                // A narrow shape can cover half a screen pixel with fully opaque master texels.
                let half = SCALE * SCALE / 2;
                let swatch = |texels| {
                    Img::from_fn(SCALE, SCALE, 4, |x, y| {
                        [1.0, 0.4, 0.2, if y * SCALE + x < texels { 1.0 } else { 0.0 }]
                    })
                };
                if p.light == Light::Lamp {
                    let mut lamp = swatch(half);
                    let before = lamp.data.clone();
                    assert!(grade_master(&mut lamp, &p, key).unwrap().is_none());
                    assert_eq!(lamp.data, before, "{file}");
                    continue;
                }
                for texels in [0, half] {
                    let error = grade_master(&mut swatch(texels), &p, key).unwrap_err();
                    assert!(error.to_string().contains(&file), "{error}");
                }
                let mut visible = swatch(half + 1);
                let lit = grade_master(&mut visible, &p, key).unwrap().unwrap();
                assert!(lit.max > 0.0 && lit.max <= top(&p) + 1e-6, "{file}");
            }
        }
    }

    #[test]
    fn a_part_is_measured_where_it_covers_the_pixel() {
        let grey = img::srgb_encode(0.18);
        // Half the image is the part, the rest is clear; one screen pixel in 32 is brighter.
        let im = Img::from_fn(8 * SCALE, 8 * SCALE, 4, |x, y| {
            let (px, py) = (x / SCALE, y / SCALE);
            let v = if px == 0 && py == 0 {
                img::srgb_encode(0.30)
            } else {
                grey
            };
            [v, v, v, if px < 4 { 1.0 } else { 0.0 }]
        });
        let l = measure(&im).unwrap();
        assert!(near(l.p50, 0.18) && near(l.max, 0.30) && l.p95 < 0.2, "{l:?}");
        assert!(measure(&Img::new(SCALE, SCALE, 4)).is_none(), "nothing there");
    }

    #[test]
    fn the_dither_keeps_the_mean_and_true_black() {
        let v = 20.3 / 255.0;
        let out = dithered(&Img::from_fn(256, 256, 4, |x, _| {
            if x < 128 {
                [v, v, v, 1.0]
            } else {
                [0.0, 0.0, 0.0, 1.0]
            }
        }));
        let lit: Vec<f32> = out
            .data
            .chunks_exact(4)
            .enumerate()
            .filter(|(i, _)| i % 256 < 128)
            .map(|(_, p)| p[0] * 255.0)
            .collect();
        let mean = lit.iter().sum::<f32>() / lit.len() as f32;
        assert!((mean - 20.3).abs() < 0.02, "{mean}");
        assert!(lit.iter().all(|p| (p - 20.0).abs() < 0.01 || (p - 21.0).abs() < 0.01));
        assert!(out
            .data
            .chunks_exact(4)
            .enumerate()
            .all(|(i, p)| i % 256 < 128 || p[0] == 0.0));
    }

    #[test]
    fn plates_do_not_touch_in_the_atlas() {
        for v in 0..VIEWS.len() {
            let boxes: Vec<[usize; 2]> = plates(v)
                .iter()
                .flat_map(|p| {
                    p.keys
                        .iter()
                        .map(|_| [p.rect[2] as usize * RUNTIME, p.rect[3] as usize * RUNTIME])
                })
                .collect();
            let width = boxes.iter().map(|b| b[0]).max().unwrap() + 2 * PAD;
            let (at, height) = shelves(&boxes, width);
            assert!(width <= 4096 && height <= 4096, "{width}x{height}");
            for i in 0..boxes.len() {
                let ([x, y], [w, h]) = (at[i], boxes[i]);
                assert!(x >= PAD && y >= PAD && x + w + PAD <= width && y + h + PAD <= height);
                for j in 0..i {
                    let ([u, t], [a, b]) = (at[j], boxes[j]);
                    let apart = x + w + PAD <= u || u + a + PAD <= x || y + h + PAD <= t || t + b + PAD <= y;
                    assert!(apart, "{i} and {j}");
                }
            }
        }
    }

    #[test]
    fn the_grain_is_specks_only() {
        let soot = Img::from_fn(256, 256, 3, |x, y| {
            let v = 0.2 + 0.1 * (x as f32 / 256.0) + if (x * 7 + y * 13) % 5 == 0 { 0.05 } else { 0.0 };
            [v, v, v, 1.0]
        });
        let t = grain_tile(&soot);
        let over = |light: bool| {
            let part = t.data.chunks_exact(4).filter(|p| (p[0] > 0.5) == light);
            part.map(|p| p[3]).fold(0.0_f32, f32::max)
        };
        assert!(over(true) <= 3.0 * GRAIN_OPACITY.0 + 1e-4 && over(false) <= 3.0 * GRAIN_OPACITY.1 + 1e-4);
        assert!(over(true) > 0.0 && over(false) > 0.0);
    }
}
